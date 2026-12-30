#!/usr/bin/env python3
"""Make a leak-free clone of the repository at a task's parent commit, plus the run's settings (plan 5.2).

The source repository is only read: the bundle is built from a ref that exists in a temporary
bare copy. The clone holds the parent and its ancestors, no `origin`, and no path of the source.
Settings and run.json are written next to the clone, never inside it.
"""
import argparse
import datetime
import json
import os
import shutil
import subprocess
import sys
import tempfile

import common
import taskfile


class LeakError(Exception):
    pass


def verify_clone(clone, parent):
    """Fail loudly unless the clone holds nothing past `parent` and has no remote."""
    allowed = set(common.git(clone, "rev-list", parent).split())
    refs = common.git(clone, "for-each-ref", "--format=%(refname) %(objectname)").splitlines()
    for line in refs:
        name, sha = line.split(" ")
        if sha not in allowed and common.git(clone, "rev-parse", sha + "^{commit}", check=False).strip() not in allowed:
            raise LeakError("ref %s points past the parent: %s" % (name, sha))
    reachable = set(common.git(clone, "rev-list", "--all").split())
    if not reachable <= allowed:
        raise LeakError("commits outside the parent's history are reachable: %s" % sorted(reachable - allowed)[:3])
    # Unreachable commits would still be readable with `git show <sha>`, so check every commit object too.
    objects = common.git(clone, "cat-file", "--batch-all-objects", "--batch-check=%(objecttype) %(objectname)")
    extra = [l.split()[1] for l in objects.splitlines() if l.startswith("commit ") and l.split()[1] not in allowed]
    if extra:
        raise LeakError("commit objects outside the parent's history are stored: %s" % extra[:3])
    if common.git(clone, "remote").strip():
        raise LeakError("the clone still has a remote: %s" % common.git(clone, "remote").split())
    if common.git(clone, "rev-parse", "HEAD").strip() != parent:
        raise LeakError("HEAD is not the parent commit")


def verify_no_paths(clone, paths):
    """No text file in .git (config, logs, packed-refs ...) may name the given paths."""
    for root, dirs, files in os.walk(os.path.join(clone, ".git")):
        if os.path.basename(root) == "objects":
            dirs[:] = []
            continue
        for n in files:
            with open(os.path.join(root, n), "rb") as f:
                data = f.read()
            for p in paths:
                if p.encode() in data:
                    raise LeakError("%s names %s" % (os.path.join(root, n), p))


def make_clone(repo, parent, dest):
    """Clone `repo` at `parent` into `dest` (must not exist). Returns the full parent sha."""
    repo = os.path.realpath(repo)
    parent = common.git(repo, "rev-parse", "--verify", parent + "^{commit}").strip()
    if os.path.exists(dest):
        raise LeakError("destination already exists: %s" % dest)
    tmp = tempfile.mkdtemp(prefix="bench-bundle-")
    try:
        bare = os.path.join(tmp, "copy.git")
        # A bare copy of the source: refs are created and deleted here, never in the source.
        common.git(tmp, "clone", "--bare", "--quiet", repo, bare)
        for line in common.git(bare, "for-each-ref", "--format=%(refname)").split():
            common.git(bare, "update-ref", "-d", line)
        common.git(bare, "update-ref", "refs/heads/bench", parent)
        bundle = os.path.join(tmp, "task.bundle")
        common.git(bare, "bundle", "create", "--quiet", bundle, "refs/heads/bench")
        common.git(tmp, "clone", "--quiet", "--branch", "bench", bundle, dest)
        common.git(dest, "remote", "remove", "origin")
        common.git(dest, "reflog", "expire", "--expire=now", "--all")
        # The bundle's own refs left behind by the clone (packed-refs, FETCH_HEAD) must be gone too.
        verify_clone(dest, parent)
        verify_no_paths(dest, [repo, tmp])
    except BaseException:
        shutil.rmtree(dest, ignore_errors=True)
        raise
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    return parent


def task_parent(repo, commits):
    """The parent of the first task commit. Refuses when any task commit is already in that parent's
    history: `git show <commit>` in the clone would print the answer."""
    commits = [common.git(repo, "rev-parse", "--verify", c + "^{commit}").strip() for c in commits]
    parent = common.git(repo, "rev-parse", "--verify", commits[0] + "^").strip()
    for c in commits:
        try:
            common.git(repo, "merge-base", "--is-ancestor", c, parent)
        except RuntimeError:
            continue
        raise LeakError("task commit %s is in the history of the parent %s: the clone would hold the answer" % (c[:12], parent[:12]))
    return commits, parent


def task_range(repo, base, target):
    """(base, target) as full shas. The clone ends at `base` itself; refuses when `base` is not an ancestor of `target`."""
    base, target = [common.git(repo, "rev-parse", "--verify", r + "^{commit}").strip() for r in (base, target)]
    try:
        if base == target:
            raise RuntimeError
        common.git(repo, "merge-base", "--is-ancestor", base, target)
    except RuntimeError:
        raise LeakError("start %s is not an ancestor of end %s" % (base[:12], target[:12]))
    return base, target


def write_run_files(base, clone, task, setup, parent, commits, target=None, start=None):
    settings = os.path.join(base, "settings.json")
    with open(settings, "w") as f:
        json.dump({"enabledPlugins": {"claude-mem@thedotmack": False}}, f, indent=2)
        f.write("\n")
    run = os.path.join(base, "run.json")
    with open(run, "w") as f:
        info = {"task": task, "setup": setup, "parent": parent, "commits": commits, "clone": clone,
                "started_at": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")}
        if target:  # range mode: the clone ends at the start commit, or at the start patch on top of it
            info.update(base=parent, target=target, parent=start or parent)
        json.dump(info, f, indent=2)
        f.write("\n")
    return settings, run


def run_setup(command, clone, log):
    """The task's setup command in the fresh clone, with its output in `log`. It runs outside the walls,
    with the user's own environment, because installing dependencies can need the network and a login."""
    with open(log, "w") as f:
        code = subprocess.run(["/bin/sh", "-c", command], cwd=clone, stdout=f, stderr=subprocess.STDOUT).returncode
    if code != 0:
        with open(log) as f:
            tail = f.read()[-800:]
        raise RuntimeError("the setup command ended with exit %d:\n%s" % (code, tail))


def main(argv=None):
    here = os.path.dirname(os.path.abspath(__file__))
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--task-file", help="JSON task file (taskfile.py); replaces --repo, --commit, --base, --target and --task")
    ap.add_argument("--repo", help="source repository (read only; default: this one)")
    ap.add_argument("--commit", action="append",
                    help="a task commit; repeat for a task of several, oldest first. The clone ends at the first one's parent")
    ap.add_argument("--base", help="range mode: the start commit; the clone ends at it (use with --target, not --commit)")
    ap.add_argument("--target", help="range mode: the end commit, which the clone must not hold")
    ap.add_argument("--task", help="task id, for run.json")
    ap.add_argument("--setup", required=True, help="setup name, for run.json")
    ap.add_argument("--root", required=True,
                    help="folder that holds all runs; each run gets a new random sub-folder named bn<random>")
    a = ap.parse_args(argv)
    task = None
    if a.task_file:
        if a.repo or a.commit or a.base or a.target or a.task:
            ap.error("--task-file names the repository, the commits and the task: give no other flag for them")
        try:
            task = taskfile.load(a.task_file)
        except taskfile.TaskError as e:
            ap.error("%s: %s" % (a.task_file, e))
        a.repo, a.base, a.target, a.task = task["repo"], task["base"], task["target"], task["task"]
    a.repo = a.repo or os.path.dirname(here)
    if not a.task:
        ap.error("give --task, or --task-file")
    if bool(a.commit) == bool(a.base or a.target) or bool(a.base) != bool(a.target):
        ap.error("give --task-file, --commit, or --base together with --target")

    try:
        if a.commit:
            (commits, parent), target = task_parent(a.repo, a.commit), None
        else:
            (parent, target), commits = task_range(a.repo, a.base, a.target), []
        os.makedirs(a.root, exist_ok=True)
        # A random name: an agent that lists the runs folder learns nothing about the task or setup.
        base = tempfile.mkdtemp(prefix="bn", dir=a.root)
        clone = os.path.join(os.path.realpath(base), "clone")
        make_clone(a.repo, parent, clone)
        start = taskfile.commit_start_patch(task, clone) if task else parent
        if task and task["setup"]:
            run_setup(task["setup"], clone, os.path.join(base, "setup.log"))
            try:
                verify_clone(clone, start)
            except LeakError as e:
                raise LeakError("after the setup command the clone is no longer leak-free: %s" % e)
    except (LeakError, RuntimeError, taskfile.TaskError) as e:
        if "base" in locals():
            shutil.rmtree(base, ignore_errors=True)
        print("clone failed: %s" % e, file=sys.stderr)
        return 1
    settings, run = write_run_files(os.path.realpath(base), clone, a.task, a.setup, parent, commits, target, start)
    print("clone:    %s (branch bench at %s)\nsettings: %s\nrun.json: %s" % (clone, start[:12], settings, run))
    return 0


if __name__ == "__main__":
    sys.exit(main())
