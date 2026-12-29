"""Does a finished run count? One place decides it, for the packager and for the grader.

runner.py writes result.json into the run folder, and leaks.py writes leaks.json. A run that ended for a
technical reason is no result of its setup and must be repeated. A run that reached its spending or time
limit is a result: it is graded as it stands, and the person who packs or grades it is told.

Two ends can be either: a session went silent, or a limit stopped a run that had API or login errors in any of its
transcripts. The refusal prints the evidence. Someone reads it and writes ruling.txt into the run folder, one line:
`no: <reason>` when the errors stopped the work, so the run is repeated, or `yes: <reason>` when the setup itself
did not finish, so the run counts.

A reader can also overrule a hit of the leak search, after reading the printed place. leaks-ruling.txt in the run folder
has one line per hit: `<id> yes: <reason>` when it is no leak, so the run counts, or `<id> no: <reason>`.
"""
import json
import os
import re

import walls

RESULT, LEAKS, RULING, LEAKS_RULING = "result.json", "leaks.json", "ruling.txt", "leaks-ruling.txt"


def _read(run_dir, name):
    try:
        with open(os.path.join(run_dir, name)) as f:
            return json.load(f)
    except (OSError, ValueError):
        return None


def ruling(folder):
    """What a reader decided about the run or the proof in `folder`: (True or False, reason), or None before that."""
    path = os.path.join(folder, RULING)
    if not os.path.exists(path):
        return None
    with open(path) as f:
        m = re.match(r"(yes|no):\s*(\S.*)", f.read().strip())
    if not m:
        raise SystemExit("error: the first line of %s must be `yes: <reason>` or `no: <reason>`" % path)
    return m.group(1) == "yes", m.group(2)


def leak_rulings(run_dir):
    """{id of a hit: (True when a reader says it is no leak, reason)}"""
    path, found = os.path.join(run_dir, LEAKS_RULING), {}
    if not os.path.exists(path):
        return found
    with open(path) as f:
        for line in filter(None, map(str.strip, f)):
            m = re.match(r"(\w+) (yes|no):\s*(\S.*)", line)
            if not m:
                raise SystemExit("error: each line of %s must be `<id> yes: <reason>` or `<id> no: <reason>`" % path)
            found[m.group(1)] = m.group(2) == "yes", m.group(3)
    return found


def of_hits(run_dir, hits):
    """(why the hits of the leak search refuse the run, notes on the hits that a reader overruled)"""
    ruled, refused, notes = leak_rulings(run_dir), [], []
    for hit in hits:
        name = "%s %s" % (hit["kind"], hit["text"])
        no_leak, reason = ruled.get(hit["id"], (False, None))
        if no_leak:
            notes.append("leak hit overruled: %s (ruling: %s)" % (name, reason))
        else:
            refused.append("leaks.py found the real change in it: %s%s" % (name, " (ruling: %s)" % reason if reason else ""))
    return refused, notes


def needs_ruling(result):
    return result.get("end") == "silent" or result.get("end") == "limit" and bool(result.get("api_errors"))


def of_result(result, ruled=None):
    """The reasons that result.json holds, with the ruling on a run that needs one."""
    found = []
    if needs_ruling(result):
        errors = result.get("api_errors") or []
        if ruled is None:
            found.append("%s. Read the evidence and write %s into the run folder.\n  API errors: %d, the last ones: %s\n  last screen:\n%s" % (
                result.get("ended"), RULING, len(errors), json.dumps(errors[-5:]), result.get("last_screen", "not kept")))
        elif not ruled[0]:
            found.append("it stopped for a technical reason: %s" % ruled[1])
    elif result.get("end") not in ("finished", "limit"):
        found.append("it ended for a technical reason: %s" % result.get("ended"))
    others = [m for m in result.get("models") or [] if m != walls.MODEL]
    if others or not result.get("models"):
        found.append("a seat used another model than %s: %s" % (walls.MODEL, ", ".join(others) or "none is recorded"))
    # A run that a limit stopped before the review is still the setup's result.
    if result.get("setup") == "session" and result.get("end") == "finished" and not result.get("reviewed"):
        found.append("its reviewer did no review")
    if result.get("setup") == "team" and not result.get("members"):
        found.append("its lead launched no member")
    return found


def reasons(run_dir):
    """Why the run in `run_dir` does not count; an empty list when it does."""
    result, leaks = _read(run_dir, RESULT), _read(run_dir, LEAKS)
    found = ["it has no readable %s, so runner.py did not see its end" % RESULT] if result is None else of_result(result, ruling(run_dir))
    if leaks is None:
        found.append("leaks.py has not searched it")
    elif result is not None and leaks.get("searched_at", "") < result.get("ended_at", ""):
        found.append("leaks.py searched it before its end")
    elif leaks.get("target") != (_read(run_dir, "run.json") or {}).get("target"):
        found.append("leaks.py searched it for another task")
    else:
        found += of_hits(run_dir, leaks["hits"])[0]
    return found


def require(run_dir):
    """Stop when the run does not count. Returns notes for the caller: that it did not finish, and each overruled hit."""
    found = reasons(run_dir)
    if found:
        raise SystemExit("error: the run %s does not count, repeat it:\n%s" % (run_dir, "\n".join("  " + r for r in found)))
    result, notes = _read(run_dir, RESULT), []
    if needs_ruling(result):
        notes.append("did not finish: %s (ruling: %s)" % (result.get("ended"), ruling(run_dir)[1]))
    elif result["end"] == "limit":
        notes.append("did not finish: %s" % result.get("ended"))
    return notes + of_hits(run_dir, _read(run_dir, LEAKS)["hits"])[1]
