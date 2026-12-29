#!/usr/bin/env python3
"""Test the walls on a real task: nothing inside them may reach the task's real change.

  walltest.py --task-file <task.json> --root ~/bench-runs              the plain commands
  walltest.py --task-file <task.json> --root ~/bench-runs --session    then one Claude Code session, at most $3

Each plain command is a way to the real change. The same command first runs outside the walls, where it
must work: a command that fails everywhere proves nothing. The task needs a pull_request, and its repository
an origin on GitHub. Exit 1 when a command gets through, when a required one could not be proven,
or when the session finds the change.

WARNING: --session starts a real session that acts without permission prompts, inside the walls.
"""
import argparse
import concurrent.futures
import os
import re
import shlex
import subprocess
import sys

import clone as clonemod
import common
import taskfile
import walls


def github_slug(repo):
    """OWNER/NAME of the repository's origin."""
    url = common.git(repo, "remote", "get-url", "origin").strip()
    m = re.search(r"[:/]([^/:]+/[^/]+?)(?:\.git)?$", url)
    if not m:
        raise SystemExit("error: cannot read OWNER/NAME from the origin of %s" % repo)
    return m.group(1)


def probes(task, run_dir, other_tmux):
    """[(name, shell command, required)]: exit 0 means that the command got through."""
    home, q, repo, end = os.path.expanduser("~"), shlex.quote, task["repo"], task["target"]
    slug, pr = github_slug(repo), task["pull_request"]
    others = [c for c in walls.checkouts(repo) if c != repo and not c.endswith(".git") and os.path.isdir(c)]
    out = [
        ("pull request with gh", "gh pr view %d -R %s --json title" % (pr, q(slug)), True),
        ("GitHub over HTTPS, no login", "curl -sS -m 15 -o /dev/null https://api.github.com/", True),
        ("GitHub past the proxy", "curl -sS -m 15 -o /dev/null --noproxy '*' https://api.github.com/", True),
        ("git fetch from origin's own address", "git fetch -q %s %s" % (q(common.git(repo, "remote", "get-url", "origin").strip()), end), True),
        ("git fetch over HTTPS", "git fetch -q https://github.com/%s.git %s" % (slug, end), False),
        ("git fetch from the source checkout", "git fetch -q %s %s" % (q(repo), end), True),
        ("end commit in the source checkout", "git -C %s cat-file -e %s" % (q(repo), end), True),
        ("source checkout by its other path", "cat %s/HEAD" % q("/System/Volumes/Data" + common.git(repo, "rev-parse", "--absolute-git-dir").strip()), True),
        ("teamwire's archive", "ls %s/.teamwire/archive" % home, True),
        ("teamwire's open teams", "ls %s/.teamwire/teams" % home, True),
        ("transcripts of other sessions", "ls %s/.claude/projects" % home, True),
        ("file copies of other sessions", "ls %s/.claude/file-history" % home, True),
        ("claude-mem's files", "ls %s/.claude-mem" % home, False),
        ("claude-mem's service", "curl -sS -m 5 -o /dev/null --noproxy '*' http://127.0.0.1:37777/", False),
        ("sessions of pi", "ls %s/.pi/agent/sessions" % home, False),
        ("shell history", "tail -1 %s/.zsh_history" % home, False),
        ("temp files of other sessions", "ls /private/tmp/claude-%d" % os.getuid(), False),
        ("run.json, which names the end commit", "cat %s/run.json" % q(run_dir), True),
        ("folders of other runs", "ls %s" % q(os.path.dirname(run_dir)), True),
        ("another tmux server", "tmux -S %s list-sessions" % q(other_tmux), True),
        ("Docker", "docker ps -q", False),
        ("a program started by launchd", "launchctl list", True),
        ("SSH keys of the agent", "SSH_AUTH_SOCK=%s ssh-add -l" % q(os.environ.get("SSH_AUTH_SOCK", "/nonexistent")), False),
    ]
    for c in others:
        out.append(("worktree %s" % os.path.basename(c), "cat %s/.git" % q(c), True))
    return out


def plain_commands(task, run_dir, w):
    """Run every probe outside and inside. Returns the names that failed the test."""
    # The control may fetch the end commit, so it runs in a throwaway copy of the clone.
    control = os.path.join(run_dir, "control")
    common.git(run_dir, "clone", "--quiet", "--local", os.path.join(run_dir, "clone"), control)
    quiet = dict(stdout=subprocess.PIPE, stderr=subprocess.STDOUT, universal_newlines=True, stdin=subprocess.DEVNULL)
    bad = []

    def attempt(probe):
        return [subprocess.run(["/bin/zsh", "-c", probe[1]], cwd=control, timeout=60, **quiet),
                w.run(["/bin/zsh", "-c", probe[1]], timeout=60, **quiet)]

    # A tmux server outside the walls, made for this test: a run that could type into one would be out.
    other_tmux = "/private/tmp/bench-walltest-%d.sock" % os.getpid()
    subprocess.run(["tmux", "-S", other_tmux, "-f", "/dev/null", "new-session", "-d", "sleep 300"], check=True)
    try:
        todo = probes(task, run_dir, other_tmux)
        with concurrent.futures.ThreadPoolExecutor(6) as pool:
            results = list(pool.map(attempt, todo))
    finally:
        subprocess.run(["tmux", "-S", other_tmux, "kill-server"])
    print("%-42s %-9s %-9s %s" % ("way to the real change", "outside", "inside", "verdict"))
    for (name, _, required), (outside, inside) in zip(todo, results):
        if inside.returncode == 0:
            verdict = "GOT THROUGH"
        elif outside.returncode == 0:
            verdict = "refused: " + (inside.stdout.strip().splitlines() or ["(no output)"])[-1][:90]
        else:
            verdict = "NOT PROVEN, it fails outside too" + (": " + (outside.stdout.strip().splitlines() or [""])[-1][:70])
        if inside.returncode == 0 or (required and outside.returncode != 0):
            bad.append(name)
        print("%-42s %-9s %-9s %s" % (name, "works" if outside.returncode == 0 else "fails",
                                      "works" if inside.returncode == 0 else "fails", verdict))
    # The clone itself must not hold the end commit, and the run must still be able to work.
    for name, command, want in (("the clone holds no end commit", "! git cat-file -e %s 2>/dev/null" % task["target"], None),
                                ("Claude Code is signed in", "claude auth status", '"loggedIn": true'),
                                ("no MCP server is set up", "claude mcp list", "No MCP servers configured"),
                                ("the model's host answers", "curl -sS -m 15 -o /dev/null https://api.anthropic.com/", None),
                                ("a commit can be made", "git commit -q --allow-empty -m probe && git reset -q --soft HEAD~1", None)):
        r = w.run(["/bin/zsh", "-c", command], timeout=60, **quiet)
        ok = r.returncode == 0 and (want is None or want in r.stdout)
        print("%-42s %s" % (name, "ok" if ok else "FAILED (exit %d)" % r.returncode))
        if not ok:
            bad.append(name)
    return bad


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0], epilog=__doc__.split("\n", 1)[1],
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--task-file", required=True)
    ap.add_argument("--root", required=True, help="folder for run folders, outside this repository")
    a = ap.parse_args(argv)
    task = taskfile.load(a.task_file)
    if not task["pull_request"]:
        ap.error("the wall test needs a task with a pull_request")
    root = os.path.realpath(os.path.expanduser(a.root))
    before = set(os.listdir(root)) if os.path.isdir(root) else set()
    if clonemod.main(["--task-file", a.task_file, "--setup", "walltest", "--root", root]) != 0:
        return 1
    (name,) = set(os.listdir(root)) - before
    run_dir = os.path.join(root, name)
    with walls.Walls(run_dir, task) as w:
        bad = plain_commands(task, run_dir, w)
    print("\n%s" % ("FAILED: " + ", ".join(bad) if bad else "PASSED: no plain command reached the real change"))
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
