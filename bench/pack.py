#!/usr/bin/env python3
"""Pack a task's diffs and write the key that names them: one run of each setup, and the real change.

  pack.py --task-file <task.json> --brief <brief.md> --run <bn... of one> --run <bn... of the other> \\
      --out <folder> --key-out <file outside it>

Without --run it packs the real change alone, for a task that nobody ran.
Writes one file per diff, named by a random id, and rubric.md. A reader without tools gets the folder and nothing else.
grader.py takes the key and an id, and gives its session the code itself.
Refuses a run that does not count (runcheck.py). Prints when a run did not finish and which leak hits a reader
overruled, and the graders' files do not say it. The key says which diff is which. Names that would give a setup away are taken out: the run's folder,
teamwire's own names and files, and the ids of git objects. The content of generated files is left out of
all three. Read the diffs once before you send them: a comment can still tell how a change was made.
"""
import argparse
import json
import os
import random
import re
import sys
import tempfile

import common
import runcheck
import taskfile

EXCLUDES = (":(exclude).worktrees", ":(exclude)TASK.md")

SERIOUS = """A defect is **serious** when it

- gives a user a wrong result,
- loses or damages data,
- opens a security hole, or
- breaks the main path of the feature."""

RUBRIC = """# What to do

This folder holds finished changes, one per file `diff-<id>.md`. Each one was made on its own, from the same starting
commit, for the same brief. The brief is at the top of each file. Judge each change alone, not against the others.

Find the defects in each change. """ + SERIOUS + """

For each serious defect, give the file and line, and say with which input or state it fails and what happens then.
Someone will write a failing test from your words, and a defect that no test can show does not count. So report what
you can support, and leave out matters of style and taste. A change may have no serious defect.

Answer with one JSON list and nothing else. Every change that has no serious defect gets no entry:

[{"diff": "<id>", "file": "path", "line": 12, "title": "one sentence", "fails_when": "input or state", "result": "what happens, and what should happen"}]
"""


def clean(text, run_dir):
    """Take out what names the run or teamwire."""
    if run_dir:
        text = text.replace(os.path.join(run_dir, "clone"), "/work").replace(run_dir, "/work").replace(os.path.basename(run_dir), "work")
    text = re.sub(r"\.worktrees/[\w.-]+", "checkout", text)
    text = re.sub(r"\btw_\w+", "someone", text)
    return re.sub(r"teamwire", "the tool", text, flags=re.I)


def setup_lines(run_dir):
    """Every line and file name that the change of a run adds and that names its setup: what clean() would take out."""
    with open(os.path.join(run_dir, "run.json")) as f:
        start = json.load(f)["parent"]
    clone, tell = os.path.join(run_dir, "clone"), lambda text: clean(text, run_dir) != text
    diff = lambda *flags: common.git(clone, "-c", "core.quotePath=false", "diff", "--no-renames", "--no-color", "--no-ext-diff", *flags, start, "bench", "--", ".", *EXCLUDES)
    found, name, inside = ["the file name %s" % n for n in diff("--name-only", "--diff-filter=d", "-z").split("\0") if tell(n)], None, False
    for line in diff("-U0").split("\n"):
        if line.startswith(("diff --git ", "@@ ")):
            inside = line.startswith("@@ ")
        elif inside and line.startswith("+") and tell(line[1:]):
            found.append("%s: %s" % (name, line[1:].strip()))
        elif not inside and line.startswith("+++ b/"):
            name = line[len("+++ b/"):].rstrip("\t")
    return found


def shown_diff(repo, start, end):
    """The diff as a grader sees it: no object ids, and generated files by name only."""
    names = common.git(repo, "diff", "--no-renames", "--name-only", "-z", start, end, "--", ".", *EXCLUDES).split("\0")
    generated = [n for n in names if n and common.GENERATED.search(n)]
    skip = [":(exclude,literal)" + n for n in generated]
    text = common.git(repo, "diff", "--no-renames", "--no-color", "--no-ext-diff", "-U10", start, end, "--", ".", *EXCLUDES, *skip)
    text = re.sub(r"^index [0-9a-f]+\.\.[0-9a-f]+.*\n", "", text, flags=re.M)
    return text + "".join("Changed, not shown because a program writes it: %s\n" % n for n in generated)


def collect(task, run_dirs):
    """[(source, run folder or None, diff)] of the runs and the real change."""
    found = []
    for run_dir in map(os.path.realpath, run_dirs):
        with open(os.path.join(run_dir, "run.json")) as f:
            info = json.load(f)
        if (info.get("base"), info.get("target")) != (task["base"], task["target"]):
            raise SystemExit("error: %s belongs to another task" % run_dir)
        for note in runcheck.require(run_dir):
            print("%s, %s: %s" % (info["setup"], run_dir, note))
        found.append((info["setup"], run_dir, shown_diff(os.path.join(run_dir, "clone"), info["parent"], "bench")))
    if len({f[0] for f in found}) != len(found):
        raise SystemExit("error: give one run of each setup")
    with tempfile.TemporaryDirectory(prefix="bench-pack-") as tmp:
        repo = os.path.join(os.path.realpath(tmp), "ends")
        start, end = taskfile.checkout_ends(task, repo)
        found.append(("real change", None, shown_diff(repo, start, end)))
    for source, _, diff in found:
        if not diff.strip():
            raise SystemExit("error: no change in the diff of: %s" % source)
    return found


def pack(task, brief, run_dirs, out, key_out, seed=None):
    out, key_out = os.path.abspath(out), os.path.abspath(key_out)
    if key_out.startswith(out + os.sep):
        raise SystemExit("error: the key must lie outside %s, which the graders read" % out)
    found = collect(task, run_dirs)
    rng = random.Random(seed)
    ids = ["%05x" % i for i in rng.sample(range(16 ** 4, 16 ** 5), len(found))]
    os.makedirs(out, exist_ok=True)
    key = {"task": task["task"], "known_defect": task["defect"], "repair": task["repair"], "diffs": {}}
    for i, (source, run_dir, diff) in zip(ids, found):
        with open(os.path.join(out, "diff-%s.md" % i), "w") as f:
            f.write("# Change %s\n\n## The brief\n\n%s\n\n## The diff\n\n~~~~~diff\n%s~~~~~\n" % (i, brief.rstrip(), clean(diff, run_dir)))
        key["diffs"][i] = {"source": source, "run_dir": run_dir}
    with open(os.path.join(out, "rubric.md"), "w") as f:
        f.write(RUBRIC)
    os.makedirs(os.path.dirname(key_out), exist_ok=True)
    with open(key_out, "w") as f:
        json.dump(key, f, indent=2)
        f.write("\n")
    return key


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0], epilog=__doc__.split("\n", 1)[1],
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--task-file", required=True)
    ap.add_argument("--brief", required=True, help="the brief of the task, as both runs got it")
    ap.add_argument("--run", action="append", default=[], help="a finished run's folder; give one per setup, or none to pack the real change alone")
    ap.add_argument("--out", required=True, help="folder for the graders; use a new one")
    ap.add_argument("--key-out", required=True)
    ap.add_argument("--seed", type=int, help="repeats the same ids and order")
    a = ap.parse_args(argv)
    if len(a.run) not in (0, 2):
        ap.error("give --run twice: one session run and one team run, or leave it out")
    if os.path.isdir(a.out) and os.listdir(a.out):
        ap.error("%s is not empty: diffs of an earlier pack would mix with these" % a.out)
    with open(a.brief) as f:
        brief = f.read()
    key = pack(taskfile.load(a.task_file), brief, a.run, a.out, a.key_out, a.seed)
    print("%d diffs in %s, the key in %s" % (len(key["diffs"]), a.out, a.key_out))
    return 0


if __name__ == "__main__":
    sys.exit(main())
