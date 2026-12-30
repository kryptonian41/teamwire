#!/usr/bin/env python3
"""Turn each claimed defect into a failing test, or drop it.

  prove.py --list --claims <claims.json> [--claims <second grader>]
  prove.py --task-file <task.json> --brief <brief.md> --key <key.json> --claims <claims.json> [--claims <second grader>] \\
      --groups <groups.json> --root ~/bench-runs --out <folder> --cap-usd 5

claims.json is a grader's answer: the JSON list that rubric.md asks for. First someone groups the claims, so
that a defect which two claims name counts once. --list prints the claims with their names, and nothing about
which setup made a diff. Two claims of one diff are one defect when one repair fixes both. groups.json is a
JSON list of such groups, [["claude-1", "other-2"]], or [] when every claim is a defect of its own.

For each defect, a fresh session gets the graded change, without a hint of which setup made it, and commits two
things: a proof, which adds new files only, and a fix. This script then runs the proof before and after the fix:

  waits for a reader   the proof fails on the graded change, and passes after the fix
  not proven           the session worked, and its proof did not hold or it found the claim false
  no answer            the session did not do its work. The exit code is 1, and the next call tries again

Two exit codes cannot show why a proof fails. So a reader opens each waiting proof in its folder under --out,
which has proof.patch, fix.patch, the output before and after, and the session's words. The reader writes
ruling.txt there, one line: `yes: <reason>` when the proof fails for the claimed reason and the brief asks for
the behaviour, else `no: <reason>`. The same call again then counts a yes as proven, and starts no session for
a defect that has its answer.

WARNING: this starts one real session per defect, inside the walls. --rehearse costs nothing.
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
import runcheck
import runner
import taskfile
import walls

PROMPT = """Someone read a finished change and claims that it holds a defect. Find out whether that is true. The repository is {clone}. The change is the newest commit of the branch `bench`; `git show` prints it. It was made for the brief at the end.

The claim:

{claim}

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


CLAIM = """- file: {file}, line {line}
- defect: {title}
- it fails when: {fails_when}
- result: {result}"""


def claim_text(claims):
    """The claims that name one defect, in the readers' own words."""
    fields = ("file", "line", "title", "fails_when", "result")
    text = "\n\n".join(runner.fill(CLAIM, **{k: c.get(k, "not given") for k in fields}) for c in claims)
    return text if len(claims) == 1 else "%d descriptions of the same defect:\n\n%s" % (len(claims), text)


def read_claims(paths):
    """[(name, claim)] of all graders. A name is the file's name and the claim's number in it."""
    claims = []
    for path in paths:
        with open(path) as f:
            claims += [("%s-%d" % (os.path.splitext(os.path.basename(path))[0], n), c) for n, c in enumerate(json.load(f), 1)]
    if len({name for name, _ in claims}) != len(claims):
        raise SystemExit("error: give each claims file its own name")
    return claims


def defects_of(claims, groups):
    """[[(name, claim), ...]]: one entry per defect, in the order of its first claim."""
    by_name, first = dict(claims), {}
    for group in groups:
        for name in group:
            if name not in by_name:
                raise SystemExit("error: a group names %s, and there is no such claim" % name)
            if name in first:
                raise SystemExit("error: the claim %s is in two groups" % name)
            first[name] = group[0]
        if len({by_name[name]["diff"] for name in group}) > 1:
            raise SystemExit("error: the group %s holds claims about different diffs" % ", ".join(group))
    found = {}
    for name, claim in claims:
        found.setdefault(first.get(name, name), []).append((name, claim))
    return list(found.values())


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


def judge(w, graded, command, out, ended="finished"):
    """(verdict, reason). Runs the proof before and after the fix, inside the walls. `ended`: how the session ended."""
    if ended != "finished":
        return "no answer", ended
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
    return "fits", "the proof fails on the graded change (exit %s) and passes after the fix" % codes[0]


def graded_clone(task, task_file, source, root, setup):
    """A new run folder whose clone holds the graded change as its newest commit. Returns (run folder, that commit)."""
    os.makedirs(root, exist_ok=True)
    own = tempfile.mkdtemp(prefix="graded-", dir=root)  # two graders may start at the same time
    if clonemod.main(["--task-file", task_file, "--setup", setup, "--root", own]) != 0:
        raise SystemExit(1)
    (name,) = os.listdir(own)
    run_dir = os.path.join(own, name)
    with tempfile.TemporaryDirectory(prefix="bench-prove-") as tmp:
        link = os.path.join(os.path.realpath(tmp), "clone")
        os.symlink(os.path.join(run_dir, "clone"), link)
        return run_dir, tree_of(task, source, link)


def prove(task, task_file, brief, claims, source, root, out, cap_usd, rehearse):
    run_dir, graded = graded_clone(task, task_file, source, root, "proof")
    clone = os.path.join(run_dir, "clone")
    with walls.Walls(run_dir, task) as w:
        claude = runner.stand_in(w) if rehearse else "claude"
        d = runner.Driver(w, cap_usd, 1.0, claude, log=lambda *t: print(*t, flush=True))
        command_file, words = os.path.join(d.ctl, "command.txt"), os.path.join(d.ctl, "words.md")
        setup = "The dependencies are installed." if task["setup"] else ""
        text = runner.fill(PROMPT, clone=clone, command=command_file, words=words, setup=setup, claim=claim_text(claims), brief=brief)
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
        verdict, reason = judge(w, graded, command, out, ended)
        if os.path.exists(words):
            shutil.copy(words, os.path.join(out, "words.md"))
    return {"verdict": verdict, "reason": reason, "usd": round(d.spent, 4), "usd_by_model": d.models,
            "command": command, "run_dir": run_dir}


def settle(result, folder):
    """(verdict, reason) with the reader's ruling on a proof whose exit codes fit."""
    if result["verdict"] != "fits":
        return result["verdict"], result["reason"]
    ruled = runcheck.ruling(folder)
    if ruled is None:
        return "waits for a reader", "%s; write %s into %s" % (result["reason"], runcheck.RULING, folder)
    return "proven" if ruled[0] else "not proven", "the reader: %s" % ruled[1]


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0], epilog=__doc__.split("\n", 1)[1],
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    listing = "--list" in (sys.argv[1:] if argv is None else argv)
    ap.add_argument("--list", action="store_true", help="print the claims for the reader who groups them; needs only --claims")
    ap.add_argument("--claims", action="append", required=True, help="a grader's JSON list; repeat per grader")
    ap.add_argument("--groups", required=not listing, help="JSON list of the claims that name one defect; [] for none")
    ap.add_argument("--task-file", required=not listing)
    ap.add_argument("--brief", required=not listing)
    ap.add_argument("--key", required=not listing, help="the key that pack.py wrote")
    ap.add_argument("--root", required=not listing, help="folder for run folders, outside this repository")
    ap.add_argument("--out", required=not listing, help="folder for the proofs, outside this repository")
    ap.add_argument("--cap-usd", type=float, required=not listing, help="limit of each defect's session")
    ap.add_argument("--rehearse", action="store_true", help="start a stand-in for Claude Code, which costs nothing")
    a = ap.parse_args(argv)
    claims = read_claims(a.claims)
    if a.list:
        for name, claim in sorted(claims, key=lambda c: str(c[1].get("diff"))):
            print("%s, about diff %s\n%s\n" % (name, claim.get("diff"), claim_text([claim])))
        return 0
    task = taskfile.load(a.task_file)
    with open(a.key) as f:
        key = json.load(f)
    with open(a.brief) as f:
        brief = f.read()
    with open(a.groups) as f:
        groups = json.load(f)
    root = os.path.realpath(os.path.expanduser(a.root))
    for name, claim in claims:
        if claim.get("diff") not in key["diffs"]:
            raise SystemExit("error: claim %s: no diff %r in the key" % (name, claim.get("diff")))
    total, rows = 0.0, []
    for defect in defects_of(claims, groups):
        names, texts = [n for n, _ in defect], [c for _, c in defect]
        source = key["diffs"][texts[0]["diff"]]
        out = os.path.join(os.path.abspath(a.out), names[0])
        result_file, old = os.path.join(out, "result.json"), None
        if os.path.exists(result_file):
            with open(result_file) as f:
                old = json.load(f)
            if old["claims"] != texts:
                raise SystemExit("error: %s holds the answer to other claims. To prove %s again, remove that folder" % (out, ", ".join(names)))
        if old is None or old["verdict"] == "no answer":
            os.makedirs(out, exist_ok=True)
            result = prove(task, a.task_file, brief, texts, source, root, out, a.cap_usd, a.rehearse)
            result.update(usd=round(result["usd"] + (old["usd"] if old else 0), 4), claims=texts)  # every try was paid for
            with open(result_file, "w") as f:
                json.dump(result, f, indent=2)
                f.write("\n")
            old = result
        total += old["usd"]
        rows.append((" + ".join(names), source["source"], texts[0].get("title", "")) + settle(old, out))
    for source in sorted({v["source"] for v in key["diffs"].values()}):
        mine = [r for r in rows if r[1] == source]
        count = lambda verdict: sum(r[3] == verdict for r in mine)
        print("\n%s: %d defects claimed, %d proven, %d wait for a reader, %d not proven, %d no answer" % (
            source, len(mine), count("proven"), count("waits for a reader"), count("not proven"), count("no answer")))
        for name, _, title, verdict, reason in mine:
            print("  %s  %s: %s (%s)" % (name, verdict, title, reason))
    print("\nThe known defect of the real change: %s" % (key["known_defect"] or "none given"))
    print("price of the proofs: $%.2f" % total)
    unanswered = [r[0] for r in rows if r[3] == "no answer"]
    if unanswered:
        print("ERROR: no answer for %s. The counts above are not complete. The same call tries them again." % ", ".join(unanswered))
    return 1 if unanswered else 0


if __name__ == "__main__":
    sys.exit(main())
