"""Read a task file: one JSON file that describes one finished change to replay.

The file lives outside this repository, because it names a repository, commits and tests that must
not enter it. `load` refuses a file inside it.

Required: task (id), repo (path), base and target (start and end commit), test_files (paths of the
real change's tests, read from target), test (shell command), size (medium or large).
Optional: setup (shell command run in each fresh clone), defect and repair (the known defect and the
commit that repaired it; both or neither), pull_request (number), and three lists that open the walls
for one task: read (more folders the run may read), local_ports (services on this Mac it may call)
and hosts (more hosts it may reach).

In `test`, {files} becomes the test files and {junit} the path of a JUnit report to write. With
{junit} each test is graded on its own, else the whole command is one test.
"""
import json
import os

import common

REQUIRED = {"task": str, "repo": str, "base": str, "target": str, "test_files": list, "test": str, "size": str}
OPTIONAL = {"setup": str, "defect": str, "repair": str, "pull_request": int, "read": list, "local_ports": list, "hosts": list}
SIZES = ("medium", "large")


class TaskError(Exception):
    pass


def _commit(repo, field, value):
    try:
        return common.git(repo, "rev-parse", "--verify", "--quiet", value + "^{commit}").strip()
    except RuntimeError:
        raise TaskError("%s: no commit %s in %s" % (field, value, repo))


def is_ancestor(repo, old, new):
    try:
        common.git(repo, "merge-base", "--is-ancestor", old, new)
    except RuntimeError:
        return False
    return True


def _check_fields(raw):
    known = dict(REQUIRED, **OPTIONAL)
    for k in REQUIRED:
        if not raw.get(k):
            raise TaskError("the field %s is missing or empty" % k)
    for k, v in raw.items():
        if k not in known:
            raise TaskError("unknown field %s" % k)
        if v is not None and not isinstance(v, known[k]):
            raise TaskError("%s must be a JSON %s" % (k, {str: "string", int: "number", list: "list"}[known[k]]))
    if raw["size"] not in SIZES:
        raise TaskError("size must be one of %s" % ", ".join(SIZES))
    if bool(raw.get("defect")) != bool(raw.get("repair")):
        raise TaskError("defect and repair belong together: give both or neither")


def load(path):
    """The task as a dict with full commit ids, a real repo path and every optional field present."""
    here = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    if os.path.realpath(path).startswith(os.path.realpath(here) + os.sep):
        raise TaskError("keep the task file outside %s: it names another repository's code" % here)
    with open(path) as f:
        raw = json.load(f)
    _check_fields(raw)
    task = {k: [] if t is list else None for k, t in OPTIONAL.items()}
    task.update({k: v for k, v in raw.items() if v is not None})
    task["repo"] = repo = os.path.realpath(os.path.expanduser(task["repo"]))
    for k in ("base", "target", "repair"):
        if task[k]:
            task[k] = _commit(repo, k, task[k])
    if task["base"] == task["target"] or not is_ancestor(repo, task["base"], task["target"]):
        raise TaskError("base %s is not an ancestor of target %s" % (task["base"][:12], task["target"][:12]))
    if task["repair"] and is_ancestor(repo, task["repair"], task["target"]):
        raise TaskError("repair %s is already part of target %s" % (task["repair"][:12], task["target"][:12]))
    for p in task["test_files"]:
        if not common.git(repo, "ls-tree", "--name-only", task["target"], "--", p).strip():
            raise TaskError("test file %s does not exist at target %s" % (p, task["target"][:12]))
    return task
