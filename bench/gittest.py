"""Helpers that build tiny throwaway git repositories for tests."""
import json
import os
import subprocess

import walls

ENV = dict(os.environ, GIT_AUTHOR_NAME="t", GIT_AUTHOR_EMAIL="t@t", GIT_COMMITTER_NAME="t",
           GIT_COMMITTER_EMAIL="t@t", GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_SYSTEM=os.devnull)


def git(repo, *args):
    r = subprocess.run(["git", "-C", repo] + list(args), stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                       universal_newlines=True, env=ENV)
    if r.returncode:
        raise RuntimeError("git %s: %s" % (" ".join(args), r.stderr))
    return r.stdout.strip()


def init(path):
    os.makedirs(path)
    git(path, "init", "-q")
    git(path, "checkout", "-q", "-b", "develop")
    git(path, "config", "commit.gpgsign", "false")
    return path


def commit(repo, files, msg="c", remove=()):
    """Write {path: text}, delete `remove`, commit everything, return the full sha."""
    for p, text in files.items():
        full = os.path.join(repo, p)
        os.makedirs(os.path.dirname(full), exist_ok=True)
        with open(full, "w") as f:
            f.write(text)
    for p in remove:
        os.remove(os.path.join(repo, p))
    git(repo, "add", "-A")
    git(repo, "commit", "-q", "-m", msg)
    return git(repo, "rev-parse", "HEAD")


def ended(run_dir, setup, target, leaks=(), **changes):
    """Write what runner.py and leaks.py leave in the folder of a run that counts, with `changes` to its result.
    `leaks` holds the hits, or is None for a run that was not searched. `ruling` and `leaks_ruling` are a reader's decisions."""
    rulings = {"ruling.txt": changes.pop("ruling", None), "leaks-ruling.txt": changes.pop("leaks_ruling", None)}
    result = {"setup": setup, "end": "finished", "ended": "finished", "ended_at": "2026-12-29T10:00:00Z", "models": [walls.MODEL],
              "reviewed": True if setup == "session" else None, "members": 2 if setup == "team" else None}
    searched_at = changes.pop("searched_at", "2026-12-29T10:05:00Z")
    searched_for = changes.pop("searched_for", target)
    files = {"result.json": dict(result, **changes)}
    if leaks is not None:
        files["leaks.json"] = {"target": searched_for, "searched_at": searched_at, "hits": list(leaks)}
    for name, text in rulings.items():
        if text:
            with open(os.path.join(run_dir, name), "w") as f:
                f.write(text + "\n")
        elif os.path.exists(os.path.join(run_dir, name)):
            os.remove(os.path.join(run_dir, name))
    for name in ("result.json", "leaks.json"):
        path = os.path.join(run_dir, name)
        if os.path.exists(path):
            os.remove(path)
        if name in files:
            with open(path, "w") as f:
                json.dump(files[name], f)


SILENT = {"end": "silent", "ended": "session builder went silent after 2 reminders", "last_screen": "> _", "reviewed": False,
          "api_errors": ["10:00 rate_limit: You've hit your limit"]}
LIMITED = {"end": "limit", "ended": "time limit reached", "api_errors": ["10:00 rate_limit: You've hit your limit"]}
HITS = ({"id": "aaaa1111", "kind": "line", "text": "total = add_up(cart)"}, {"id": "bbbb2222", "kind": "pull-request", "text": "PR 41"})
# Every kind of run that does not count: (setup, what is wrong, a part of the refusal).
UNCOUNTED = (
    ("session", {"end": "technical", "ended": "session builder is gone"}, "technical reason: session builder is gone"),
    ("session", {"models": ["claude-opus-4-8", walls.MODEL]}, "another model than %s: claude-opus-4-8" % walls.MODEL),
    ("session", {"models": []}, "another model"),
    ("session", SILENT, "API errors: 1, the last ones: [\"10:00 rate_limit: You've hit your limit\"]"),
    ("session", SILENT, "last screen:\n> _"),
    ("session", dict(SILENT, ruling="no: the login had ended"), "technical reason: the login had ended"),
    ("session", LIMITED, "time limit reached. Read the evidence"),
    ("session", dict(LIMITED, ruling="no: the account had no usage left"), "technical reason: the account had no usage left"),
    ("session", {"reviewed": False}, "reviewer did no review"),
    ("team", {"members": 0}, "launched no member"),
    ("team", {"members": 0, "end": "limit", "ended": "time limit reached"}, "launched no member"),
    ("team", {"leaks": None}, "has not searched it"),
    ("team", {"leaks": HITS}, "found the real change in it: line total = add_up(cart)"),
    ("team", {"leaks": HITS, "leaks_ruling": "aaaa1111 yes: the run wrote it in two parts"}, "found the real change in it: pull-request PR 41"),
    ("team", {"leaks": HITS[:1], "leaks_ruling": "aaaa1111 no: it came from a web page"}, "real change in it: line total = add_up(cart) (ruling: it came from a web page)"),
    ("team", {"leaks": HITS[:1], "leaks_ruling": "aaaa1111 yes"}, "<id> yes: <reason>"),
    ("team", {"searched_for": "f" * 40}, "for another task"),
    ("team", {"searched_at": "2026-12-29T09:00:00Z"}, "before its end"))


def lines(n, tag="x"):
    return "".join("%s %d\n" % (tag, i) for i in range(n))
