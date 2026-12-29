"""Does a finished run count? One place decides it, for the packager and for the grader.

runner.py writes result.json into the run folder, and leaks.py writes leaks.json. A run that ended for a
technical reason is no result of its setup and must be repeated. A run that reached its spending or time
limit is a result: it is graded as it stands, and the person who packs or grades it is told.
"""
import json
import os

import walls

RESULT, LEAKS = "result.json", "leaks.json"


def _read(run_dir, name):
    try:
        with open(os.path.join(run_dir, name)) as f:
            return json.load(f)
    except (OSError, ValueError):
        return None


def of_result(result):
    """The reasons that result.json holds."""
    found = []
    if result.get("end") not in ("finished", "limit"):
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
    found = ["it has no readable %s, so runner.py did not see its end" % RESULT] if result is None else of_result(result)
    if leaks is None:
        found.append("leaks.py has not searched it")
    elif result is not None and leaks.get("searched_at", "") < result.get("ended_at", ""):
        found.append("leaks.py searched it before its end")
    elif leaks.get("target") != (_read(run_dir, "run.json") or {}).get("target"):
        found.append("leaks.py searched it for another task")
    elif leaks.get("hits") != 0:
        found.append("leaks.py found the real change in it: %s hits" % leaks.get("hits"))
    return found


def require(run_dir):
    """Stop when the run does not count. Returns "" or, for a run that a limit stopped, a note that says so."""
    found = reasons(run_dir)
    if found:
        raise SystemExit("error: the run %s does not count, repeat it:\n%s" % (run_dir, "\n".join("  " + r for r in found)))
    result = _read(run_dir, RESULT)
    return "did not finish: %s" % result.get("ended") if result["end"] == "limit" else ""
