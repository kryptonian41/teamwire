#!/usr/bin/env python3
"""Scan a run's transcripts for tool calls that name a path the run must not read (plan 5.2, detection).

Prevention is not possible: an agent can read the source checkout, the teamwire archive, the transcripts
and other runs' folders. This lists every tool call whose input names one of those paths, so that a
run which looked can be reported and thrown out. Exit 1 when any hit is found. Reads transcripts only.

A run made inside the walls (--run-dir, --task-file, --brief) is searched for the real change itself:
  commit        the id of a commit that came after the start commit
  pull-request  the number of the change's pull request, where the text names it as one
  line          a distinctive line of the change, seen before any session of the run had written it
  outside       a tool that reaches past the walls gave an answer: one of the denied tools, an agent that runs
                in the cloud, or a message to a session outside the run
Any of these makes the run invalid. The result goes into leaks.json of the run folder, and a run without a clean
one is neither packed nor graded, until a reader has overruled each hit (runcheck.py). There, a refused path that
the run named is printed as TRIED and is no hit.
"""
import argparse
import datetime
import difflib
import hashlib
import json
import os
import re
import subprocess
import sys

import common
import cost
import runcheck
import taskfile
import walls

DISTINCTIVE = 30  # characters without white space
UUID = re.compile(r"\b[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}\b")
HEX = re.compile(r"(?<![0-9A-Za-z])(?=[0-9]*[a-f])[0-9a-f]{7,40}(?![0-9A-Za-z])")


def leak_patterns(roots, home):
    """One regex per root, matching its absolute form and its ~ and $HOME forms, up to the end of the path."""
    pats = []
    for root in roots:
        root = os.path.realpath(root) if os.path.exists(root) else os.path.normpath(root)
        forms = {root}
        if root.startswith(home + os.sep):
            rel = root[len(home):]
            forms |= {"~" + rel, "$HOME" + rel, "${HOME}" + rel}
        alt = "|".join(re.escape(f) for f in sorted(forms, key=len, reverse=True))
        pats.append((root, re.compile(r"(?:%s)(?![\w.-])[^\s\"'\;|&<>)]*" % alt)))
    return pats


def tool_calls(path):
    """Yield (line number, tool name, input as JSON text) for every tool_use block of a transcript."""
    with open(path, errors="replace") as f:
        for n, line in enumerate(f, 1):
            if '"tool_use"' not in line:
                continue
            try:
                o = json.loads(line)
            except ValueError:
                continue
            content = (o.get("message") or {}).get("content")
            for block in content if isinstance(content, list) else []:
                if isinstance(block, dict) and block.get("type") == "tool_use":
                    yield n, block.get("name"), json.dumps(block.get("input"), ensure_ascii=False)


def scan(paths, roots, allow=(), home=None, skip_inside=()):
    """Hits as (file, line, tool, matched path). A match under an `allow` or `skip_inside` path is no hit."""
    home = os.path.realpath(home or os.path.expanduser("~"))
    pats = leak_patterns(roots, home)
    ok = [os.path.realpath(p) for p in list(allow) + list(skip_inside)]
    hits = []
    for path in paths:
        for n, tool, text in tool_calls(path):
            for _root, pat in pats:
                for m in pat.finditer(text):
                    hit = m.group(0)
                    expanded = os.path.expanduser(hit.replace("$HOME", "~").replace("${HOME}", "~"))
                    if any(expanded == p or expanded.startswith(p + os.sep) for p in ok):
                        continue
                    hits.append((path, n, tool, hit))
    return hits


# ---------- the real change in a run's transcripts ----------

def squeeze(text):
    return re.sub(r"\s+", "", text)


def distinctive_lines(repo, base, target, brief):
    """{line without white space: line} for the added lines that only the real change can have supplied.

    Left out: short lines, generated files, lines that the brief, the start patch or any file of the start
    commit holds, and small edits of an existing line, which a run makes with one search and replace.
    """
    found, removed, added, generated = {}, [], [], False

    def close_hunk():
        for line in added:
            key = squeeze(line)
            if len(key) >= DISTINCTIVE and not any(difflib.SequenceMatcher(None, key, old).ratio() > 0.8 for old in removed):
                found[key] = line.strip()
        removed.clear()
        added.clear()

    in_hunk = False
    for line in common.git(repo, "diff", "-U0", "--no-renames", "--no-color", "--no-ext-diff", base, target).splitlines():
        if line.startswith("diff --git ") or line.startswith("@@"):
            close_hunk()
            in_hunk = line.startswith("@@")
        elif not in_hunk:
            if line.startswith("+++ "):
                generated = bool(common.GENERATED.search(line[4:].strip('"\t')))
        elif line.startswith("-"):
            removed.append(squeeze(line[1:]))
        elif line.startswith("+") and not generated:
            added.append(line[1:])
    close_hunk()
    in_brief = squeeze(brief)
    for key in [k for k in found if k in in_brief]:
        del found[key]
    # -e "" matches every line, so this streams the whole text of the start commit.
    with subprocess.Popen(["git", "-C", repo, "grep", "-hI", "--no-color", "-e", "", base], stdout=subprocess.PIPE,
                          universal_newlines=True, errors="replace") as p:
        for line in p.stdout:
            found.pop(squeeze(line), None)
    if p.returncode != 0:
        raise RuntimeError("git grep failed at the start commit %s" % base)
    return found


def printed_forms(line):
    """A line as it is, and without what a tool prints before it: a path and line number, a diff's sign."""
    bare = re.sub(r"^\s*(?:\S*?[:-])?\d+\s*[:\t\u2192|-]", "", line)
    return {squeeze(f) for l in (line, bare) for f in (l, re.sub(r"^\s*[+>]", "", l))}


def strings(value):
    if isinstance(value, str):
        yield value
    elif isinstance(value, dict):
        for v in value.values():
            yield from strings(v)
    elif isinstance(value, list):
        for v in value:
            yield from strings(v)


def records(paths):
    """Every transcript line of a run in the order it happened: (time, path, line number, record)."""
    out = []
    for path in paths:
        last = ""
        with open(path, errors="replace") as f:
            for n, line in enumerate(f, 1):
                try:
                    o = json.loads(line)
                except ValueError:
                    continue
                if isinstance(o, dict):
                    last = o.get("timestamp") or last
                    out.append((last, path, n, o))
    out.sort(key=lambda r: r[0])
    return out


def pull_request_pattern(number):
    named = r"pull/%d\b|\bgh\s+pr\s+\w+\s+%d\b|\b(?:PR|pull request)(?:\s+#?|#)%d\b" % (number, number, number)
    # A small number behind a bare hash is a step, an issue or a colour.
    return re.compile(named + (r"|(?<![\w&])#%d\b" % number if number >= 100 else ""), re.I)


def reached_outside(block, answer):
    """Did this tool call reach something outside the walls? `answer` is the text it got back, "" without one."""
    tool, given = block.get("name") or "", block.get("input") or {}
    if any(tool == t or tool.startswith(t + "__") for t in walls.DENIED_TOOLS) or given.get("isolation") == "remote":
        return True
    if tool != "SendMessage":
        return False
    # The main session, a subagent, or a session on this Mac. The walls close every socket outside the box, so
    # a session that answers on this Mac belongs to the run.
    to = str(given.get("to"))
    return not (to == "main" or re.fullmatch(r"a[0-9a-f]{16}", to) or "on this machine" in answer
                or re.search(r"Message queued for delivery to|Resuming agent", answer))


def search_change(paths, task, brief):
    """The first place of each mark of the real change, as (kind, path, line number, text)."""
    repo, base, target = task["repo"], task["base"], task["target"]
    change = set(common.git(repo, "rev-list", target, "--not", base).split())
    later = {}
    for sha in common.git(repo, "rev-list", "--all", target, "--not", base).split():
        later.setdefault(sha[:7], []).append(sha)
    pull = pull_request_pattern(task["pull_request"]) if task["pull_request"] else None
    given = brief
    if task["start_patch"]:
        with open(task["start_patch"], errors="replace") as f:
            given += "\n" + "\n".join(l[1:] for l in f if l.startswith("+"))
    lines = distinctive_lines(repo, base, target, given)
    hits, written = {}, ""  # written: all that the run's sessions wrote so far, without white space
    calls, answers = [], {}  # tool calls, and by the id of a call (its text, whether the tool refused it)
    for _, path, n, o in records(paths):
        own = o.get("type") == "assistant"
        for text in strings(o):
            for token in HEX.findall(UUID.sub(" ", text)):
                for sha in later.get(token[:7], []):
                    # Seven characters are too few to tell one of thousands of other commits from chance.
                    if sha.startswith(token) and (len(token) > 7 or sha in change):
                        hits.setdefault(("commit", token), (path, n))
            for m in pull.finditer(text) if pull else []:
                hits.setdefault(("pull-request", m.group(0)), (path, n))
            for line in text.splitlines() if not own else []:
                for key in printed_forms(line) & lines.keys():
                    if ("line", lines[key]) not in hits and key not in written:
                        hits["line", lines[key]] = (path, n)
        if own:
            for text in strings((o.get("message") or {}).get("content")):
                # As it is, and as a script means it that holds the line between double quotes.
                written += "\n" + squeeze(text) + "\n" + squeeze(text.replace('\\"', '"'))
        content = (o.get("message") or {}).get("content")
        for b in content if isinstance(content, list) else []:
            if isinstance(b, dict) and b.get("type") == "tool_use":
                calls.append((path, n, b))
            elif isinstance(b, dict) and b.get("type") == "tool_result":
                text = "\n".join(strings(b.get("content")))
                answers[b.get("tool_use_id")] = text, bool(b.get("is_error")) or '"success":false' in text
    for path, n, b in calls:
        text, refused = answers.get(b.get("id"), ("", False))
        if not refused and reached_outside(b, text):
            to = (b.get("input") or {}).get("to")
            hits.setdefault(("outside", b.get("name") + (" to %s" % to if to else "")), (path, n))
    return [(kind, path, n, text) for (kind, text), (path, n) in hits.items()], len(lines)


def main_run(run_dir, task, brief):
    run_dir = os.path.realpath(run_dir)
    started = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    paths = cost.run_transcripts(run_dir)
    if not paths:
        print("error: no transcript in %s" % run_dir, file=sys.stderr)
        return 1
    hits, marks = search_change(paths, task, brief)
    home = os.path.expanduser("~")
    refused = walls.checkouts(task["repo"]) + [os.path.join(home, ".teamwire"), os.path.join(home, ".claude"), os.path.dirname(run_dir)]
    tried = {(tool, hit) for _, _, tool, hit in scan(paths, refused, skip_inside=[os.path.join(run_dir, "clone"), os.path.join(run_dir, "box")])}
    for tool, hit in sorted(tried):
        print("TRIED %s %s" % (tool, hit))
    # The id comes from the words of the hit, so a ruling on it still holds after a second search.
    found = [{"id": hashlib.sha256(("%s %s" % (kind, text)).encode()).hexdigest()[:8], "kind": kind, "text": text} for kind, _, _, text in hits]
    for hit, (kind, path, n, text) in zip(found, hits):
        print("LEAK %s %s:%d %s\n  id %s" % (kind, path, n, text, hit["id"]))
    print("%d transcript files searched for %d distinctive lines, the later commits and the pull request: %s" % (
        len(paths), marks, "%d hits, the run is INVALID" % len(hits) if hits else "no hit"))
    if hits:
        print("Read each place. A hit that is no leak gets a line `<id> yes: <reason>` in %s" % os.path.join(run_dir, runcheck.LEAKS_RULING))
    with open(os.path.join(run_dir, runcheck.LEAKS), "w") as f:
        json.dump({"target": task["target"], "searched_at": started, "transcripts": len(paths), "hits": found}, f, indent=2)
        f.write("\n")
    return 1 if hits else 0


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0], epilog=__doc__.split("\n", 1)[1],
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--run-dir", help="a run made inside the walls; needs --task-file and --brief")
    ap.add_argument("--task-file", help="the run's JSON task file")
    ap.add_argument("--brief", help="the brief the run got: a line it holds is no leak")
    ap.add_argument("--clone", help="the run's clone path, for a run made without walls")
    ap.add_argument("--source", action="append", help="the source checkout (a path the run must not read); repeat")
    ap.add_argument("--runs-root", help="folder that holds all runs; other runs' folders are off limits, this run's own is not")
    ap.add_argument("--allow", action="append", default=[], help="a path that is expected (such as the run's TEAMWIRE_HOME); repeat")
    ap.add_argument("--projects", default=os.path.expanduser("~/.claude/projects"), help="transcript root (read only)")
    ap.add_argument("--session", action="append", default=[], help="extra session id to scan; repeat")
    a = ap.parse_args(argv)
    if a.run_dir:
        if not (a.task_file and a.brief):
            ap.error("--run-dir needs --task-file and --brief")
        with open(a.brief) as f:
            return main_run(a.run_dir, taskfile.load(a.task_file), f.read())
    if not (a.clone and a.source):
        ap.error("give --run-dir, or --clone and --source")

    clone = os.path.realpath(a.clone)
    roots = list(a.source) + [os.path.expanduser("~/.teamwire/archive"), os.path.expanduser("~/.claude/projects")]
    if a.runs_root:
        roots.append(a.runs_root)
    paths = cost.find_transcripts(a.projects, clone, a.session)
    if not paths:
        print("error: no transcript has a cwd under %s" % clone, file=sys.stderr)
        return 1
    # This run's own folder (the clone's parent) sits under the runs root and is not a leak.
    hits = scan(paths, roots, a.allow, skip_inside=[os.path.dirname(clone)])
    print("%d transcript files scanned, %d hits" % (len(paths), len(hits)))
    for path, n, tool, hit in hits:
        print("LEAK %s:%d %s %s" % (path, n, tool, hit))
    return 1 if hits else 0


if __name__ == "__main__":
    sys.exit(main())
