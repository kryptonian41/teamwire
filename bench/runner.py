#!/usr/bin/env python3
"""Run one task in one setup, inside the walls, from the brief to a finished branch, with no person present.

  runner.py session --task-file <task.json> --brief <brief.md> --root ~/bench-runs --cap-usd 45 --max-hours 6
  runner.py team    (the same flags)

session  One Claude Code session builds. A fresh session reviews the finished diff. The builder fixes what
         the reviewer reports, and the reviewer checks the fixes: at most two fix rounds.
team     One Claude Code session leads a teamwire team with the lead skill, with at most two fix rounds.

Both are interactive sessions in a tmux server of their own, get the same brief and rules, run on the same
model and effort, and stop at the same limits. The result is the branch `bench` of the run's clone.
result.json in the run folder holds how the run ended, its models, whether the reviewer reviewed, how many
members the lead launched, its time, its price and the words the user got. runcheck.py reads it.
Watch a run with the tmux command that the script prints.

WARNING: this starts real sessions that act without permission prompts and spend money. --rehearse starts a
stand-in program instead, which costs nothing and tests the script itself.
"""
import argparse
import datetime
import json
import os
import shutil
import sqlite3
import subprocess
import sys
import tempfile
import time
import uuid

import clone as clonemod
import common
import cost
import runcheck
import taskfile
import walls

FIX_ROUNDS = 2
IDLE_S = 20 * 60  # no transcript grew for this long, and the session's turn has ended
NUDGES = 2

RULES = """

## How this run works

- Nobody reads this session while it runs, and nobody answers a question. Decide, and say in your last message what you decided.
- The repository is {clone}. It has no remote. Push nothing and open no pull request.
- The finished work is what is committed on the branch `bench`, which is checked out there. Work that is not committed there does not count.
- {setup}
- The change must be complete: code, tests, and the documentation that the repository's own rules ask for.
- As the very last thing, when everything is finished and committed, write the word done into the file {done}
"""

REVIEW = """Review a finished change. You did not write it. The repository is {clone}, and the change is the diff from commit {base} to the branch `bench`:

    git diff {base} bench

The change was made for the brief below. Read the diff and the code around it, and run what you need to check a suspicion. Change no file of the repository and commit nothing.

Report each defect that you can support with a file and line, and say how it fails. Most serious first. A serious defect gives a user a wrong result, loses or damages data, opens a security hole, or breaks the main path of the feature. Also report each part of the brief that is missing. Leave out matters of taste.

Write the report to {report}. Its first line is `VERDICT: fix` when something must be fixed, else `VERDICT: clean`. Nobody answers a question.
As the very last thing, write the word done into the file {done}

## The brief

{brief}
"""

FIX = """A reviewer read your change. The report is in {report}. Check each finding against the code. Fix the ones that hold, with a test where one can show the defect, and say why for each one that does not. Commit the fixes on the branch `bench`. This is fix round {n} of at most {of}.
As the very last thing, write the word done into the file {done}
"""

RECHECK = """The author answered your report with new commits on `bench`. Check each of your findings again, and check the new commits for new defects. Change nothing. Write the new report to {report}, with the same first line as before. List only what still must be fixed.
As the very last thing, write the word done into the file {done}
"""

TEAM = """

## How to lead this run

- You are the lead of a teamwire team. The user is away. They agree in advance with the plan, the shape and the members you choose, and with every step for which the skill asks them, except a push or a pull request.
- Every member uses "model": "{model}" and "effort": "{effort}".
- At most {rounds} fix rounds per owner.
- Merge the finished work into the branch `bench`, and close the team before you write the last file.
"""

NUDGE = "Nobody will answer a question here. Decide yourself and carry on. When everything is finished and committed, write the word done into the file %s"


class RunEnded(Exception):
    """The run stops here for a technical reason; the text says why. Such a run is repeated."""


class LimitReached(RunEnded):
    """The run used up its money or its time. It counts as it stands."""


class WentSilent(RunEnded):
    """A session stopped without finishing. The evidence tells an API failure from a setup that gave up."""

    def __init__(self, text, screen, errors):
        super().__init__(text)
        self.screen, self.errors = screen, errors


def now():
    return datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


class Driver:
    """Starts sessions inside the walls, types into them, and waits for them within the limits."""

    def __init__(self, w, cap_usd, max_hours, claude="claude", log=print):
        self.w, self.cap, self.claude, self.log = w, cap_usd, claude, log
        self.deadline = time.time() + max_hours * 3600
        self.ctl = os.path.join(w.box, "ctl")
        self.socket = os.path.join(w.box, "tmp", "tmux.sock")
        self.prices = common.load_prices()
        self.spent, self.next_price, self.shown, self.models = 0.0, 0.0, 0, {}

    def tmux(self, *args, check=True, text=None):
        try:
            r = self.w.run(["tmux", "-S", self.socket, "-f", "/dev/null"] + list(args), stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                           universal_newlines=True, input=text, timeout=30)
        except subprocess.TimeoutExpired:
            raise RunEnded("tmux %s gave no answer within 30 seconds" % args[0])
        if check and r.returncode != 0:
            raise RunEnded("tmux %s failed: %s" % (args[0], r.stderr.strip()))
        return r.stdout

    def screen(self, name):
        return self.tmux("capture-pane", "-p", "-t", name, check=False)

    def alive(self, name):
        return name in self.tmux("list-sessions", "-F", "#{session_name}", check=False).split()

    def start(self, name, patience_s=90):
        """Open an interactive session in a tmux session called `name`. Returns its session id."""
        sid = str(uuid.uuid4())
        settings = os.path.join(self.ctl, name + "-settings.json")
        with open(settings, "w") as f:
            json.dump({"hooks": {"Stop": [{"hooks": [{"type": "command", "command": "touch '%s'" % self.stop_file(name)}]}]}}, f)
        self.tmux("new-session", "-d", "-s", name, "-x", "200", "-y", "50", "-c", os.path.join(self.w.run_dir, "clone"),
                  self.claude, "--session-id", sid, "--settings", settings, "--permission-mode", "bypassPermissions",
                  "--model", walls.MODEL, "--effort", walls.EFFORT)
        self.log("session %s started; watch it with: tmux -S %s attach -r -t %s" % (name, self.socket, name))
        old, end = None, time.time() + patience_s
        while time.time() < end:
            screen = self.screen(name)
            if not self.alive(name):
                raise RunEnded("session %s ended at its start. Its last screen:\n%s" % (name, old))
            if "\u276f" in screen and screen == old:
                break
            old = screen
            time.sleep(1.5)
        else:
            raise RunEnded("session %s showed no prompt within %d seconds. Its screen:\n%s" % (name, patience_s, old))
        return sid

    def stop_file(self, name):
        return os.path.join(self.ctl, name + "-stopped")

    def transcript(self, sid):
        for p in cost.run_transcripts(self.w.run_dir):
            if os.path.basename(p) == sid + ".jsonl":
                return p
        return None

    def send(self, name, sid, text):
        """Paste a message as one block, submit it, and see it arrive in the session's transcript."""
        if os.path.exists(self.stop_file(name)):
            os.remove(self.stop_file(name))
        before = self._size(sid)
        self.tmux("load-buffer", "-b", "message", "-", text=text)
        self.tmux("paste-buffer", "-p", "-d", "-b", "message", "-t", name)
        for _ in range(4):
            time.sleep(2)
            self.tmux("send-keys", "-t", name, "Enter")
            end = time.time() + 15
            while time.time() < end:
                if self._size(sid) > before:
                    return
                time.sleep(1)
        raise RunEnded("session %s did not take the message. Its screen:\n%s" % (name, self.screen(name)))

    def _size(self, sid):
        p = self.transcript(sid)
        return os.path.getsize(p) if p else 0

    def price(self):
        priced = cost.price_run(cost.run_transcripts(self.w.run_dir), self.prices)
        self.spent, self.models = priced["total_usd"], {m: round(v["usd"], 4) for m, v in priced["by_model"].items()}

    def check_limits(self):
        if time.time() > self.deadline:
            raise LimitReached("time limit reached")
        if time.time() < self.next_price:
            return
        try:
            self.price()
        except common.PriceError as e:
            raise RunEnded("no spending limit is possible: %s" % e)
        self.next_price = time.time() + 20
        if int(self.spent // 2) > self.shown:
            self.shown = int(self.spent // 2)
            self.log("%s spent $%.2f" % (now(), self.spent))
        if self.spent >= self.cap:
            raise LimitReached("spending limit reached: $%.2f of $%.2f" % (self.spent, self.cap))

    def wait(self, name, sid, done):
        """Until the session has written `done` and its turn has ended. A silent session gets a reminder."""
        nudges, active = 0, time.time()
        while True:
            self.check_limits()
            stopped = os.path.exists(self.stop_file(name))
            if os.path.exists(done) and (stopped or time.time() - os.path.getmtime(done) > 300):
                return
            if not self.alive(name):
                raise RunEnded("session %s is gone" % name)
            newest = max([os.path.getmtime(p) for p in cost.run_transcripts(self.w.run_dir)] or [0])
            if stopped and time.time() - max(newest, active) > IDLE_S:
                if nudges == NUDGES:
                    raise WentSilent("session %s went silent after %d reminders" % (name, NUDGES), self.screen(name),
                                     api_errors(self.transcript(sid)))
                nudges, active = nudges + 1, time.time()
                self.log("%s reminder %d to %s" % (now(), nudges, name))
                self.send(name, sid, NUDGE % done)
            time.sleep(3)

    def turn(self, name, sid, label, text):
        """Send one message and wait for the end of the work it asks for. `text` holds {done}."""
        self.next_price = 0.0  # no new work past the limit
        self.check_limits()
        done = os.path.join(self.ctl, label + "-done")
        self.send(name, sid, text.replace("{done}", done))
        self.wait(name, sid, done)
        self.log("%s %s finished" % (now(), label))

    def end(self):
        for last in (lambda: self.tmux("kill-server", check=False), self.price):
            try:
                last()
            except (RunEnded, common.PriceError) as e:
                self.log("at the end of the run: %s" % e)


def stand_in(w):
    """Copy the stand-in for Claude Code into the box, where a run may read it. Returns its path."""
    path = os.path.join(w.box, "stand-in-claude")
    shutil.copy(os.path.join(os.path.dirname(os.path.abspath(__file__)), "standin.py"), path)
    os.chmod(path, 0o755)
    return path


def words_written(path):
    """Words of the text that a session wrote for its reader."""
    total = 0
    with open(path, errors="replace") as f:
        for line in f:
            try:
                o = json.loads(line)
            except ValueError:  # the session was killed while it wrote this line
                continue
            if o.get("type") == "assistant" and not o.get("isSidechain"):
                total += sum(len(b["text"].split()) for b in o["message"].get("content") or [] if b.get("type") == "text")
    return total


def api_errors(path):
    """The last five API and login errors in a transcript, as "time kind: text"."""
    found = []
    with open(path, errors="replace") as f:
        for line in f:
            try:
                o = json.loads(line)
            except ValueError:
                continue
            if o.get("type") == "assistant" and o.get("isApiErrorMessage"):
                kind, text = o.get("error"), " ".join(b.get("text", "") for b in o["message"].get("content") or [])
            elif o.get("type") == "system" and o.get("subtype") == "api_error":  # Claude Code tried again after this one
                e = o.get("error") if isinstance(o.get("error"), dict) else {}
                kind, text = "retried", e.get("formatted") or e.get("message")
            else:
                continue
            found.append("%s %s: %s" % (o.get("timestamp"), kind, str(text)[:300]))
    return found[-5:]


def models_used(paths):
    """Every model that answered in these transcripts. Apart from the price, which stops at a model without one."""
    return sorted({model for p in paths for _, model, _, _, _ in common.assistant_records(p)})


def members_launched(twhome):
    """How many members the lead's teams started, open and closed teams together. teamwire keeps one database per team."""
    total = 0
    for folder in ("teams", "archive"):
        root = os.path.join(twhome, folder)
        for team in sorted(os.listdir(root)) if os.path.isdir(root) else []:
            if not os.path.exists(os.path.join(root, team, "team.db")):
                continue
            with tempfile.TemporaryDirectory(prefix="bench-members-") as tmp:  # reading a copy changes nothing in the box
                for name in ("team.db", "team.db-wal"):
                    if os.path.exists(os.path.join(root, team, name)):
                        shutil.copy(os.path.join(root, team, name), tmp)
                db = sqlite3.connect(os.path.join(tmp, "team.db"))
                try:
                    total += db.execute("SELECT count(*) FROM members WHERE session_id IS NOT NULL AND state IN ('started', 'removed')").fetchone()[0]
                finally:
                    db.close()
    return total


def fill(text, **values):
    """Put values in place of {names}. Not str.format: a brief may hold braces."""
    for k, v in values.items():
        text = text.replace("{%s}" % k, str(v))
    return text


def run_session(d, task, brief, rules, info):
    clone = os.path.join(d.w.run_dir, "clone")
    builder = d.start("builder")
    info["main"] = builder
    d.turn("builder", builder, "build", "Do the task in this brief.\n\n" + brief + rules)
    reviewer = d.start("reviewer")
    report = os.path.join(d.ctl, "report-1.md")
    d.turn("reviewer", reviewer, "review-1", fill(REVIEW, clone=clone, base=info["start"], report=report, brief=brief))
    for n in range(1, FIX_ROUNDS + 1):
        if not os.path.exists(report):
            raise RunEnded("the reviewer wrote no report")
        with open(report) as f:
            verdict = f.readline().strip().upper()
        info["reviewed"] = info["reviewed"] or verdict.startswith("VERDICT:")
        d.log("%s report %d: %s" % (now(), n, verdict))
        if verdict == "VERDICT: CLEAN":
            break
        d.turn("builder", builder, "fix-%d" % n, fill(FIX, report=report, n=n, of=FIX_ROUNDS))
        info["fix_rounds"] = n
        if n < FIX_ROUNDS:
            report = os.path.join(d.ctl, "report-%d.md" % (n + 1))
            d.turn("reviewer", reviewer, "review-%d" % (n + 1), fill(RECHECK, report=report))


def run_team(d, task, brief, rules, info):
    if d.claude == "claude":
        r = d.w.run(["teamwire", "install", "--harness", "claude-code", "--evidence", "builtin", "--evidence-git", "no"], install=True,
                    stdout=subprocess.PIPE, stderr=subprocess.STDOUT, universal_newlines=True, stdin=subprocess.DEVNULL, timeout=120)
        if r.returncode != 0:
            raise RunEnded("teamwire install failed: %s" % r.stdout[-500:])
    lead = d.start("lead")
    info["main"] = lead
    how = fill(TEAM, model=walls.MODEL, effort=walls.EFFORT, rounds=FIX_ROUNDS)
    d.turn("lead", lead, "lead", "/teamwire:teamwire Do the task in this brief.\n\n" + brief + rules + how)


def run_task(setup, task_file, brief_path, root, cap_usd, max_hours, rehearse=False, log=print):
    """Returns (run folder, result)."""
    task = taskfile.load(task_file)
    with open(brief_path) as f:
        brief = f.read()
    root = os.path.realpath(os.path.expanduser(root))
    before = set(os.listdir(root)) if os.path.isdir(root) else set()
    if clonemod.main(["--task-file", task_file, "--setup", setup, "--root", root]) != 0:
        raise SystemExit(1)
    (name,) = [n for n in set(os.listdir(root)) - before if n.startswith("bn")]
    run_dir = os.path.join(root, name)
    clone = os.path.join(run_dir, "clone")
    with open(os.path.join(clone, ".git", "info", "exclude"), "a") as f:
        f.write(".worktrees/\n")
    shutil.copy(brief_path, os.path.join(run_dir, "brief.md"))
    with open(os.path.join(run_dir, "run.json")) as f:
        start = json.load(f)["parent"]  # the start commit, or the start patch on top of it
    setup_rule = ("The dependencies are installed there. In another checkout, install them with: %s" % task["setup"]
                  if task["setup"] else "The repository needs no setup command.")
    rules = fill(RULES, clone=clone, setup=setup_rule)
    info = {"setup": setup, "task": task["task"], "model": walls.MODEL, "effort": walls.EFFORT, "fix_rounds": 0 if setup == "session" else None,
            "reviewed": False if setup == "session" else None,
            "cap_usd": cap_usd, "max_hours": max_hours, "start": start, "started_at": now()}
    begin = time.time()
    # The Mac must not sleep during a run.
    awake = subprocess.Popen(["/usr/bin/caffeinate", "-ims", "-w", str(os.getpid())])
    try:
        with walls.Walls(run_dir, task) as w:
            d = Driver(w, cap_usd, max_hours, stand_in(w) if rehearse else "claude", log)
            try:
                {"session": run_session, "team": run_team}[setup](d, task, brief, rules, info)
                info.update(end="finished", ended="finished")
            except LimitReached as e:
                info.update(end="limit", ended=str(e))
            except WentSilent as e:
                info.update(end="silent", ended=str(e), last_screen=e.screen, api_errors=e.errors)
            except RunEnded as e:
                info.update(end="technical", ended=str(e))
            finally:
                main = d.transcript(info["main"]) if "main" in info else None
                d.end()
            if setup == "team":
                try:
                    info["members"] = members_launched(w.env["TEAMWIRE_HOME"])
                except sqlite3.Error as e:
                    info["members"] = None
                    log("cannot count the members: %s" % e)
            info.update(models=models_used(cost.run_transcripts(run_dir)), usd=round(d.spent, 4), usd_by_model=d.models, seconds=round(time.time() - begin), ended_at=now(),
                        words_to_user=words_written(main) if main else 0,
                        commits=len(common.git(clone, "rev-list", "%s..bench" % start).split()),
                        uncommitted=bool(common.git(clone, "status", "--porcelain").strip()))
    finally:
        awake.terminate()
    with open(os.path.join(run_dir, runcheck.RESULT), "w") as f:
        json.dump(info, f, indent=2)
        f.write("\n")
    return run_dir, info


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0], epilog=__doc__.split("\n", 1)[1],
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("setup", choices=("session", "team"))
    ap.add_argument("--task-file", required=True)
    ap.add_argument("--brief", required=True, help="the same file for both setups")
    ap.add_argument("--root", required=True, help="folder for run folders, outside this repository")
    ap.add_argument("--cap-usd", type=float, required=True, help="the run is stopped at this price")
    ap.add_argument("--max-hours", type=float, required=True, help="the run is stopped after this time")
    ap.add_argument("--rehearse", action="store_true", help="start a stand-in for Claude Code, which costs nothing")
    a = ap.parse_args(argv)
    run_dir, info = run_task(a.setup, a.task_file, a.brief, a.root, a.cap_usd, a.max_hours, a.rehearse,
                             log=lambda *t: print(*t, flush=True))
    print("%s: %s, $%.2f, %d minutes, %d commits%s" % (run_dir, info["ended"], info["usd"], info["seconds"] // 60, info["commits"],
                                                      ", UNCOMMITTED WORK LEFT" if info["uncommitted"] else ""))
    # Claude Code itself can change a session's model, for one when a safeguard flags a message.
    reasons = runcheck.of_result(info)
    for reason in reasons:
        print("WARNING: this run does not count: %s" % reason)
    return 0 if info["end"] == "finished" and not reasons else 1


if __name__ == "__main__":
    sys.exit(main())
