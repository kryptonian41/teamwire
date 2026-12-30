#!/usr/bin/env python3
"""One grader reads one change, with the code at hand, and leaves its claims for prove.py.

  grader.py claude --task-file <task.json> --brief <brief.md> --key <key.json> --diff <id> \\
      --root ~/bench-runs --out <folder> --cap-usd 5 --max-minutes 60
  OPENROUTER_API_KEY="$(pi auth print-bearer-token --provider openrouter --min-expiry 1h)" grader.py pi (the same flags)

The key and the ids come from pack.py. A key with one diff needs no --diff. A fresh session gets a clone whose
newest commit is the graded change, with neutral words. It reads the code, runs what it needs, and saves a
JSON list of claims. It works inside the walls, with no setting, rule, skill, extension or MCP server of the user
or of the repository. Both graders get the same words and the same four tools: read, write, edit and shell.

pi's session has OPENROUTER_API_KEY in its environment, and could print it. After the session this script replaces the
key in every file of the run that the session wrote, and says so. It never prints the key. The setup command and
the other grader do not get it.

The session ends in one of three ways, and <out>/<grader>-<id>.result.json says which:

  finished             it ended by itself and left a valid list. An empty list says that it found nothing. Exit 0.
  reached its limit    it was stopped at its price or its time. The claims that it had saved count. Exit 0.
  NO ANSWER            it died, its provider refused it, or it left no valid list. Exit 1. The same call tries again.

The claims are in <out>/<grader>-<id>.json, and only when there is an answer. The first 6 count, and the output
says how many more were cut.

The grader reads the raw code. When the change of a run adds a line that names its setup, such as a word of teamwire
or the run's folder, no session starts, and the script prints the lines.

WARNING: this starts a real session that acts without permission prompts and spends money. --rehearse starts a
stand-in, which costs nothing, and puts "rehearsed-" in front of both file names.
"""
import argparse
import json
import os
import signal
import stat
import subprocess
import sys
import time
import uuid

import common
import cost
import pack
import prove
import runner
import taskfile
import walls

PROMPT = """Find the serious defects in a finished change. The repository is {clone}. The change is the newest commit of the branch `bench`, which is checked out there, and `git show` prints it. It was made for the brief at the end. {setup}

{serious}

Read the code around the change, and the code that calls it. Before you report a defect, check that the product can reach the state in which it fails. Run code when that settles it. You may change any file of the repository to try something out: nobody keeps your changes.

Someone will write a failing test from your words, and a defect that no test can show does not count. So report what you can support, and leave out matters of style and taste. A change may have no serious defect.

Save your claims as one JSON list in the file {claims}, at most {most} of them, the worst first. Save the list as soon as you have one claim, and update it each time you add, change or drop one. The session can be stopped at any time, and then the saved list counts. Each claim has these fields:

[{"diff": "{diff}", "file": "path", "line": 12, "title": "one sentence", "fails_when": "input or state", "result": "what happens, and what should happen", "checked": "ran or read"}]

`checked` is "ran" when you ran something that showed the defect, and "read" when you only read the code. When you have finished and found no serious defect, save the empty list []. Nobody answers a question.

## The brief

{brief}
"""

MOST = 6
POLL_S = 2
KEY, REHEARSAL_KEY, KEY_REMOVED = "OPENROUTER_API_KEY", "rehearsal-key-0000", "[key removed]"
TOLD = ("file", "title", "fails_when", "result")  # what a failing test can be written from


class Claude:
    """Claude Code in print mode. --safe-mode switches off every rule, skill, plugin, hook and MCP server."""
    name, model, effort, finished = "claude", walls.MODEL, walls.EFFORT, "end_turn"

    def __init__(self, w):
        self.w, self.sid = w, str(uuid.uuid4())

    @staticmethod
    def opening(run_dir, key):
        """What the walls open for this grader beyond what every run has."""
        return {}

    def command(self, program=None):
        return [program or "claude", "-p", "--safe-mode", "--strict-mcp-config", "--tools", "Bash,Read,Edit,Write", "--permission-mode", "bypassPermissions",
                "--session-id", self.sid, "--model", self.model, "--effort", self.effort, "--output-format", "json"]

    def paths(self):
        return cost.run_transcripts(self.w.run_dir)

    def price(self, prices):
        return cost.price_run(self.paths(), prices)

    def last(self):
        """(why the last message of the session ended, its text), or None before the first message."""
        found = None
        for path in self.paths():
            for o in records(path) if os.path.basename(path) == self.sid + ".jsonl" else []:
                if o.get("type") == "assistant" and not o.get("isSidechain"):
                    found = "an error" if o.get("isApiErrorMessage") else o["message"].get("stop_reason"), text_of(o["message"])
        return found


class Pi:
    """pi in print mode, with a config folder of its own in the box and every part from outside its program off."""
    name, model, effort, finished = "pi", "openai/gpt-6.3-astra", walls.EFFORT, "stop"
    HOME = os.path.expanduser("~/.pi/agent/install")

    def __init__(self, w):
        self.w, self.sessions = w, os.path.join(w.box, "pi", "sessions")

    @classmethod
    def release(cls):
        """The folder of the installed version. The rest of ~/.pi/agent holds logins and other sessions, and stays closed."""
        with open(os.path.join(cls.HOME, "current-version")) as f:
            return os.path.join(cls.HOME, "releases", f.read().strip())

    @classmethod
    def opening(cls, run_dir, key):
        return {"read": [cls.release()], "hosts": ["openrouter.ai"], "closed": [os.path.expanduser("~/Library/Keychains")],  # Claude's login is no part of it
                "env": {KEY: key, "PI_CODING_AGENT_DIR": os.path.join(run_dir, "box", "pi"), "PI_OFFLINE": "1"}}

    def command(self, program=None):
        return [program or os.path.join(self.release(), "node_modules", ".bin", "pi"), "-p", "--no-extensions", "--no-mcp", "--no-skills", "--no-prompt-templates",
                "--no-themes", "--no-context-files", "--no-approve", "--tools", "read,bash,edit,write", "--session-dir", self.sessions,
                "--model", "openrouter/" + self.model, "--thinking", self.effort]

    def paths(self):
        return sorted(os.path.join(d, n) for d, _, names in os.walk(self.sessions) for n in names if n.endswith(".jsonl"))

    def price(self, prices):
        return cost.price_pi(self.paths(), prices, at_list=True)

    def last(self):
        found = None
        for path in self.paths():
            for m in (o.get("message") or {} for o in records(path)):
                if m.get("role") == "assistant":
                    found = m.get("stopReason"), m.get("errorMessage") or text_of(m)
        return found


GRADERS = {g.name: g for g in (Claude, Pi)}


def records(path):
    """The whole lines of a session file. The session may be writing the last one."""
    with open(path, errors="replace") as f:
        for line in f:
            try:
                yield json.loads(line)
            except ValueError:
                pass


def text_of(message):
    return " ".join(b.get("text", "") for b in message.get("content") or [] if isinstance(b, dict) and b.get("type") == "text")


def read_list(path):
    """(the claims, None) of a valid list, or (None, what is wrong with it)"""
    try:
        with open(path) as f:
            claims = json.load(f)
    except OSError:
        return None, "it saved no list"
    except ValueError:
        return None, "its list is no valid JSON"
    if not isinstance(claims, list):
        return None, "it saved no list, but another kind of JSON"
    for n, claim in enumerate(claims[:MOST], 1):
        missing = [k for k in TOLD if not isinstance(claim, dict) or not isinstance(claim.get(k), str) or not claim[k].strip()]
        if missing:
            return None, "claim %d of its list does not say: %s" % (n, ", ".join(missing))
    return claims, None


def remove_key(key, folder, since):
    """Replace the key in every file below `folder` that changed after `since`. Returns their names, and those that cannot be read."""
    found, closed = [], []
    for d, _, names in os.walk(folder):
        for path in (os.path.join(d, n) for n in names):
            try:
                about = os.lstat(path)
                if not stat.S_ISREG(about.st_mode) or about.st_ctime < since:
                    continue
                with open(path, "rb") as f:
                    data = f.read()
                if key.encode() in data:
                    with open(path, "wb") as f:
                        f.write(data.replace(key.encode(), KEY_REMOVED.encode()))
                    found.append(os.path.relpath(path, folder))
            except OSError:
                closed.append(os.path.relpath(path, folder))
    return sorted(found), sorted(closed)


def ending(limit, code, last, normal, claims, wrong, others=()):
    """("finished", "limit" or "no answer", why). `limit` is the limit that stopped the session, or None.

    `last` is how its last message ended, and `normal` how it does in a finished session. `claims` is its list, or
    None with the reason in `wrong`. `others` are models that answered in place of the grader's. Only proof of a normal
    end makes a session finished.
    """
    if others:
        return "no answer", "another model answered: %s" % ", ".join(others)
    if limit:
        return ("limit", limit) if claims else ("no answer", "it reached its limit (%s) before it saved a claim" % limit)
    how, said = last or (None, "")
    if code != 0:
        return "no answer", "the session ended with exit code %s%s" % (code, ": " + said if said else "")
    if how != normal:
        return "no answer", "its last message ended with `%s`, not with `%s`%s" % (how, normal, ": " + said if said else "")
    return ("no answer", wrong) if claims is None else ("finished", "finished")


class Processes:
    """A session and what it started, also a program that left its process group. look() must run while its parent lives."""

    def __init__(self, pid):
        self.seen = {pid: None}
        self.look()

    def look(self):
        """{process id: when it began} of those that still run"""
        out = subprocess.run(["/bin/ps", "-axo", "pid=,ppid=,lstart="], stdout=subprocess.PIPE, universal_newlines=True, check=True).stdout
        now = {int(pid): (int(parent), began) for pid, parent, began in (l.split(None, 2) for l in out.splitlines())}
        # A process number is used again after its process ended. The first look has no time to compare with.
        self.seen = {p: now[p][1] for p, began in self.seen.items() if p in now and began in (None, now[p][1])}
        while True:
            more = {p: began for p, (parent, began) in now.items() if parent in self.seen and p not in self.seen}
            if not more:
                return self.seen
            self.seen.update(more)

    def stop(self, session):
        for sign, patience in ((signal.SIGTERM, 5), (signal.SIGKILL, 5)):
            end = time.time() + patience
            for pid in self.look():
                try:
                    os.kill(pid, sign)
                except ProcessLookupError:
                    pass
            while time.time() < end:
                session.poll()
                if not self.look():
                    return
                time.sleep(0.2)


def watch(g, session, claims_file, cap_usd, max_minutes, prices):
    """Wait for the session, and stop it at a limit. Returns (the limit or None, its exit code, its last whole list)."""
    processes, deadline, limit, saved = Processes(session.pid), time.time() + max_minutes * 60, None, None
    try:
        while session.poll() is None and not limit:
            time.sleep(POLL_S)
            processes.look()
            now = read_list(claims_file)[0]
            saved = saved if now is None else now
            spent = g.price(prices)["total_usd"]
            if spent >= cap_usd:
                limit = "spending limit: $%.2f of $%.2f" % (spent, cap_usd)
            elif time.time() > deadline:
                limit = "time limit: %g minutes" % max_minutes
        if limit and session.poll() is not None:
            limit = None  # it had ended by itself
    finally:
        processes.stop(session)
    return limit, session.wait(), saved


def tell_key(found, closed):
    if found:
        print("the key was in %d files of the session, and is replaced there: %s" % (len(found), ", ".join(found)))
    else:
        print("the key was in no file of the session")
    if closed:
        print("WARNING: these files could not be searched for the key: %s" % ", ".join(closed))


def grade(who, task, task_file, brief, diff, source, root, cap_usd, max_minutes, rehearse, key):
    """(result, claims or None) of one session"""
    run_dir, _ = prove.graded_clone(task, task_file, source, root, "grader")
    clone, begin = os.path.join(run_dir, "clone"), time.time()
    awake = subprocess.Popen(["/usr/bin/caffeinate", "-ims", "-w", str(os.getpid())])  # the Mac must not sleep now
    try:
        with walls.Walls(run_dir, task, **GRADERS[who].opening(run_dir, key)) as w:
            g, claims_file, prices = GRADERS[who](w), os.path.join(w.box, "ctl", "claims.json"), common.load_prices()
            setup = "Its dependencies were installed before the change, with `%s`." % task["setup"] if task["setup"] else ""
            with open(os.path.join(run_dir, "prompt.md"), "w") as f:
                f.write(runner.fill(PROMPT, clone=clone, setup=setup, serious=pack.SERIOUS, claims=claims_file, most=MOST, diff=diff, brief=brief))
            with open(os.path.join(run_dir, "prompt.md")) as f, open(os.path.join(run_dir, "session.log"), "w") as log:
                session = subprocess.Popen(w.command(g.command(runner.stand_in(w) if rehearse else None)), cwd=clone, env=w.env, stdin=f, stdout=log,
                                           stderr=subprocess.STDOUT, start_new_session=True)
                print("the session runs in %s" % run_dir, flush=True)
                try:
                    limit, code, saved = watch(g, session, claims_file, cap_usd, max_minutes, prices)
                finally:
                    if key:  # before anything of the session is read, printed or copied
                        tell_key(*remove_key(key, run_dir, begin - 1))
            if key:
                saved = json.loads(json.dumps(saved).replace(key, KEY_REMOVED))
            claims, wrong = (saved, None) if limit else read_list(claims_file)
            priced = g.price(prices)
            others = sorted({m.split(":long")[0] for m in priced["by_model"]} - {g.model})
            end, why = ending(limit, code, g.last(), g.finished, claims, wrong, others)
    finally:
        awake.terminate()
    cut = 0 if end == "no answer" else max(len(claims) - MOST, 0)
    claims = None if end == "no answer" else [dict(c, diff=diff) for c in claims[:MOST]]
    return {"grader": who, "model": g.model, "effort": g.effort, "diff": diff, "end": end, "ended": why, "claims": len(claims or []), "cut": cut,
            "usd": round(priced["total_usd"], 4), "seconds": round(time.time() - begin), "run_dir": run_dir}, claims


def headline(result):
    n = result["claims"]
    count = "%d claim%s" % (n, "" if n == 1 else "s") if n else "no serious defect found"
    count += " (%d more were cut)" % result["cut"] if result["cut"] else ""
    return {"finished": "finished, %s" % count, "limit": "reached its limit (%s), %s" % (result["ended"], count),
            "no answer": "NO ANSWER: %s" % result["ended"]}[result["end"]]


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0], epilog=__doc__.split("\n", 1)[1],
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("grader", choices=sorted(GRADERS))
    ap.add_argument("--task-file", required=True)
    ap.add_argument("--brief", required=True)
    ap.add_argument("--key", required=True, help="the key that pack.py wrote")
    ap.add_argument("--diff", help="the id of the graded change in the key; needed when the key holds more than one")
    ap.add_argument("--root", required=True, help="folder for run folders, outside this repository")
    ap.add_argument("--out", required=True, help="folder for the claims, outside this repository; both graders can share it")
    ap.add_argument("--cap-usd", type=float, required=True, help="the session is stopped at this price")
    ap.add_argument("--max-minutes", type=float, required=True, help="the session is stopped after this time")
    ap.add_argument("--rehearse", action="store_true", help="start a stand-in for the grader, which costs nothing")
    a = ap.parse_args(argv)
    key = os.environ.pop(KEY, "")  # out of the environment, so that no setup command and no other program gets it
    key = (REHEARSAL_KEY if a.rehearse else key) if a.grader == Pi.name else ""
    if a.grader == Pi.name and not key:
        raise SystemExit("error: %s is not set. The first lines of --help show the call that sets it" % KEY)
    with open(a.key) as f:
        diffs = json.load(f)["diffs"]
    diff = a.diff or (list(diffs)[0] if len(diffs) == 1 else None)
    if diff not in diffs:
        ap.error("give --diff, one of: %s" % ", ".join(sorted(diffs)))
    with open(a.brief) as f:
        brief = f.read()
    task = taskfile.load(a.task_file)
    out = os.path.abspath(os.path.expanduser(a.out))
    stem = os.path.join(out, "%s%s-%s" % ("rehearsed-" if a.rehearse else "", a.grader, diff))
    before = 0.0
    if os.path.exists(stem + ".result.json"):
        with open(stem + ".result.json") as f:
            old = json.load(f)
        if old["end"] != "no answer":
            raise SystemExit("error: %s is graded already. To pay for it again, move its two files away" % stem)
        before = old["usd_all_tries"]
    named = pack.setup_lines(diffs[diff]["run_dir"]) if diffs[diff]["run_dir"] else []
    if named:
        raise SystemExit("error: no session was started. The change %s names its setup, and the grader would read that:\n  %s" % (diff, "\n  ".join(named)))
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(143))  # so that the session is stopped too
    result, claims = grade(a.grader, task, a.task_file, brief, diff, diffs[diff], os.path.realpath(os.path.expanduser(a.root)), a.cap_usd,
                           a.max_minutes, a.rehearse, key)
    result["usd_all_tries"] = round(result["usd"] + before, 4)
    os.makedirs(out, exist_ok=True)
    for name, value in ((stem + ".json", claims), (stem + ".result.json", result)):
        if value is not None:
            with open(name, "w") as f:
                json.dump(value, f, indent=2)
                f.write("\n")
    print("%s on %s: %s. $%.2f at list price, %.1f minutes" % (a.grader, diff, headline(result), result["usd"], result["seconds"] / 60))
    return 1 if result["end"] == "no answer" else 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (walls.WallError, taskfile.TaskError, common.PriceError) as e:
        print("error: %s" % e, file=sys.stderr)
        sys.exit(1)
