#!/usr/bin/env python3
"""Turn each claimed defect into a failing test, or drop it.

  prove.py --task-file <task.json> --brief <brief.md> --key <key.json> --claims <claims.json> [--claims <second grader>] \\
      --root ~/bench-runs --out <folder> --cap-usd 5

claims.json is a grader's answer: the JSON list that rubric.md asks for. For each claim, a fresh session gets
the graded change, without a hint of which setup made it, and commits two things: a proof, which adds new files
only, and a fix. This script then decides alone, with no model:

  proven       the proof fails on the graded change, and passes after the fix
  not proven   anything else, with the reason

So a test that always fails proves nothing, and neither does one that the session's own fix cannot satisfy.
Read each fix once: it must repair the claimed defect, and not only please the test. Each claim gets a folder
under --out with proof.patch, fix.patch, the command, its output before and after, and the session's words.
A claim that is there already is skipped, so a stopped run can go on.

WARNING: this starts one real session per claim, inside the walls. --rehearse costs nothing.
"""
import argparse
import json
import os
import shutil
import subprocess
import sys
import tempfile

import clone as clonemod
import common
import runner
import taskfile
import walls

PROMPT = """Someone read a finished change and claims that it holds a defect. Find out whether that is true. The repository is {clone}. The change is the newest commit of the branch `bench`; `git show` prints it. It was made for the brief at the end.

The claim:

- file: {file}, line {line}
- defect: {title}
- it fails when: {fails_when}
- result: {result}

If the claim is true, prove it with two commits on `bench`, in this order:

1. The proof. Add new files only, and change no existing file. Best is a test in the repository's own style. If no test can show it, add a script that runs the code and checks the result. The proof must fail because of the claimed defect, on what the user or the caller sees, not because of a missing name or a wrong setup.
2. The smallest fix that repairs the defect. It must not touch the proof.

Write the one shell command that runs only the proof, from the folder {clone}, into the file {command}. It must end with an exit code other than 0 on the first commit, and with 0 on the second. Run it on both yourself.

If the claim is false, or you cannot show it, commit nothing. Nobody answers a question. {setup}
Write what you found into the file {words}, in at most ten sentences.
As the very last thing, write the word done into the file {done}

## The brief

{brief}
"""


def tree_of(task, source, into):
    """A clone at the graded change: the start commit plus one commit with neutral words. Returns the commit."""
    if source["run_dir"]:
        with open(os.path.join(source["run_dir"], "run.json")) as f:
            start = json.load(f)["parent"]
        repo, end = os.path.join(source["run_dir"], "clone"), "bench"
    else:
        repo = os.path.join(os.path.dirname(into), "ends")
        start, end = taskfile.checkout_ends(task, repo)
    patch = subprocess.run(["git", "-C", repo, "diff", "--binary", "--no-renames", "--no-ext-diff", start, end, "--", ".",
                            ":(exclude).worktrees", ":(exclude)TASK.md"], stdout=subprocess.PIPE, check=True).stdout
    path = os.path.join(os.path.dirname(into), "change.patch")
    with open(path, "wb") as f:
        f.write(patch)
    if common.git(into, "rev-parse", "HEAD").strip() != start:
        raise SystemExit("error: the start commit of %s differs from the task's" % repo)
    common.git(into, "apply", "--index", "--whitespace=nowarn", path)
    common.git(into, "commit", "--quiet", "--no-verify", "-m", "Make the change", env=dict(os.environ, **taskfile.IDENTITY))
    return common.git(into, "rev-parse", "HEAD").strip()


def judge(w, graded, command, out):
    """(verdict, reason). Runs the proof before and after the fix, inside the walls."""
    clone = os.path.join(w.run_dir, "clone")
    commits = common.git(clone, "rev-list", "--reverse", "%s..bench" % graded).split()
    if not commits:
        return "not proven", "the session committed no proof"
    if len(commits) != 2:
        return "not proven", "%d commits, where a proof and a fix are two" % len(commits)
    proof, fix = commits
    for name, a, b in (("proof.patch", graded, proof), ("fix.patch", proof, fix)):
        with open(os.path.join(out, name), "w") as f:
            f.write(common.git(clone, "diff", "--no-renames", "--binary", a, b))
    status = [l.split("\t", 1) for l in common.git(clone, "diff", "--no-renames", "--name-status", graded, proof).splitlines()]
    if any(s != "A" for s, _ in status):
        return "not proven", "the proof changes a file of the graded change"
    if {p for _, p in status} & set(common.git(clone, "diff", "--no-renames", "--name-only", proof, fix).splitlines()):
        return "not proven", "the fix changes the proof"
    if not command:
        return "not proven", "the session named no command"
    codes = []
    for name, commit in (("before", proof), ("after", fix)):
        # This clone is the proof's own. Files that git ignores stay, such as installed packages.
        common.git(clone, "checkout", "--quiet", "--force", "--detach", commit)
        common.git(clone, "clean", "-fdq")
        try:
            r = w.run(["/bin/sh", "-c", command], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL, timeout=900)
            code, text = r.returncode, r.stdout.decode("utf-8", "replace")
        except subprocess.TimeoutExpired:
            code, text = None, "[no end within 15 minutes]"
        with open(os.path.join(out, name + ".txt"), "w") as f:
            f.write("$ %s\nexit %s\n%s" % (command, code, text))
        codes.append(code)
    if codes[0] in (None, 126, 127):
        return "not proven", "the proof did not run (exit %s)" % codes[0]
    if codes[0] == 0:
        return "not proven", "the proof passes on the graded change"
    if codes[1] != 0:
        return "not proven", "the proof still fails after the fix (exit %s)" % codes[1]
    return "proven", "the proof fails on the graded change (exit %s) and passes after the fix" % codes[0]


def prove(task, task_file, brief, claim, source, root, out, cap_usd, rehearse):
    before = set(os.listdir(root)) if os.path.isdir(root) else set()
    if clonemod.main(["--task-file", task_file, "--setup", "proof", "--root", root]) != 0:
        raise SystemExit(1)
    (name,) = [n for n in set(os.listdir(root)) - before if n.startswith("bn")]
    run_dir = os.path.join(root, name)
    clone = os.path.join(run_dir, "clone")
    with tempfile.TemporaryDirectory(prefix="bench-prove-") as tmp:
        link = os.path.join(os.path.realpath(tmp), "clone")
        os.symlink(clone, link)
        graded = tree_of(task, source, link)
    with walls.Walls(run_dir, task) as w:
        claude = runner.stand_in(w) if rehearse else "claude"
        d = runner.Driver(w, cap_usd, 1.0, claude, log=lambda *t: print(*t, flush=True))
        command_file, words = os.path.join(d.ctl, "command.txt"), os.path.join(d.ctl, "words.md")
        setup = "The dependencies are installed." if task["setup"] else ""
        fields = {k: claim.get(k, "not given") for k in ("file", "line", "title", "fails_when", "result")}
        text = runner.fill(PROMPT, clone=clone, command=command_file, words=words, setup=setup, brief=brief, **fields)
        ended = "finished"
        try:
            d.turn("prover", d.start("prover"), "proof", text)
        except runner.RunEnded as e:
            ended = str(e)
        finally:
            d.end()
        command = ""
        if os.path.exists(command_file):
            with open(command_file) as f:
                command = f.read().strip()
        verdict, reason = judge(w, graded, command, out)
        if os.path.exists(words):
            shutil.copy(words, os.path.join(out, "words.md"))
    return {"verdict": verdict, "reason": reason, "session": ended, "usd": round(d.spent, 4), "usd_by_model": d.models,
            "command": command, "run_dir": run_dir}


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0], epilog=__doc__.split("\n", 1)[1],
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--task-file", required=True)
    ap.add_argument("--brief", required=True)
    ap.add_argument("--key", required=True, help="the key that pack.py wrote")
    ap.add_argument("--claims", action="append", required=True, help="a grader's JSON list; repeat per grader")
    ap.add_argument("--root", required=True, help="folder for run folders, outside this repository")
    ap.add_argument("--out", required=True, help="folder for the proofs, outside this repository")
    ap.add_argument("--cap-usd", type=float, required=True, help="limit of each claim's session")
    ap.add_argument("--rehearse", action="store_true", help="start a stand-in for Claude Code, which costs nothing")
    a = ap.parse_args(argv)
    task = taskfile.load(a.task_file)
    with open(a.key) as f:
        key = json.load(f)
    with open(a.brief) as f:
        brief = f.read()
    root = os.path.realpath(os.path.expanduser(a.root))
    claims = []
    for path in a.claims:
        with open(path) as f:
            for n, claim in enumerate(json.load(f), 1):
                if claim.get("diff") not in key["diffs"]:
                    raise SystemExit("error: %s, claim %d: no diff %r in the key" % (path, n, claim.get("diff")))
                claims.append(("%s-%d" % (os.path.splitext(os.path.basename(path))[0], n), claim))
    if len({name for name, _ in claims}) != len(claims):
        raise SystemExit("error: give each claims file its own name")
    total, rows = 0.0, []
    for name, claim in claims:
        out = os.path.join(os.path.abspath(a.out), name)
        result_file = os.path.join(out, "result.json")
        if not os.path.exists(result_file):
            os.makedirs(out, exist_ok=True)
            result = prove(task, a.task_file, brief, claim, key["diffs"][claim["diff"]], root, out, a.cap_usd, a.rehearse)
            with open(result_file, "w") as f:
                json.dump(dict(result, claim=claim), f, indent=2)
                f.write("\n")
        with open(result_file) as f:
            result = json.load(f)
        total += result["usd"]
        rows.append((name, key["diffs"][claim["diff"]]["source"], result["verdict"], claim.get("title", ""), result["reason"]))
    for source in sorted({v["source"] for v in key["diffs"].values()}):
        mine = [r for r in rows if r[1] == source]
        print("\n%s: %d claims, %d proven" % (source, len(mine), sum(r[2] == "proven" for r in mine)))
        for r in mine:
            print("  %s  %s: %s (%s)" % (r[0], r[2], r[3], r[4]))
    print("\nTwo graders can claim one defect: count it once. The known defect of the real change: %s" % (key["known_defect"] or "none given"))
    print("price of the proofs: $%.2f" % total)
    return 0


if __name__ == "__main__":
    sys.exit(main())
