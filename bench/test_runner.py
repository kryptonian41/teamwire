import contextlib
import io
import json
import os
import sqlite3
import tempfile
import types
import unittest
from unittest import mock

import runcheck
import runner
import walls


class FakeDriver:
    """Takes the place of the sessions: records each turn, and answers a review with a verdict."""

    def __init__(self, folder, verdicts):
        self.w, self.ctl, self.verdicts, self.turns = types.SimpleNamespace(run_dir=folder), folder, list(verdicts), []
        self.log = lambda *_: None

    def start(self, name):
        return name

    def turn(self, name, sid, label, text):
        self.turns.append(label)
        verdict = self.verdicts.pop(0) if label.startswith("review") else None
        if verdict:
            with open(os.path.join(self.ctl, "report-%s.md" % label.split("-")[1]), "w") as f:
                f.write(verdict + "\n")


class Runner(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.d = os.path.realpath(d.name)

    def session(self, *verdicts):
        d, info = FakeDriver(self.d, verdicts), {"start": "abc", "fix_rounds": 0, "reviewed": False}
        try:
            runner.run_session(d, {}, "brief", "rules", info)
        except runner.RunEnded as e:
            info["error"] = str(e)
        return d.turns, info

    def test_a_session_gets_two_fix_rounds_and_no_third(self):
        turns, info = self.session(*["VERDICT: fix"] * 5)
        self.assertEqual(turns, ["build", "review-1", "fix-1", "review-2", "fix-2"])
        self.assertEqual((info["fix_rounds"], info["reviewed"]), (2, True))

    def test_a_clean_report_ends_the_session(self):
        turns, info = self.session("VERDICT: clean")
        self.assertEqual((turns, info["fix_rounds"], info["reviewed"]), (["build", "review-1"], 0, True))

    def test_a_reviewer_without_a_report_or_a_verdict_did_no_review(self):
        self.assertIn("no report", self.session(None)[1]["error"])
        self.assertFalse(self.session(None)[1]["reviewed"])
        self.assertFalse(self.session(*["I could not read the diff."] * 5)[1]["reviewed"])

    def test_the_team_gets_as_many_fix_rounds_as_the_session(self):
        d, asked = FakeDriver(self.d, ()), []
        d.claude, d.turn = "stand-in", lambda name, sid, label, text: asked.append(text)
        runner.run_team(d, {}, "brief", "rules", {})
        self.assertIn("At most 2 fix rounds per owner", asked[0])

    def transcript(self, text):
        path = os.path.join(self.d, "s.jsonl")
        with open(path, "w") as f:
            f.write(text)
        return path

    @staticmethod
    def said(text, model=walls.MODEL):
        return json.dumps({"type": "assistant", "message": {"id": text, "model": model, "usage": {"input_tokens": 1},
                                                            "content": [{"type": "text", "text": text}]}}) + "\n"

    def test_a_half_written_line_does_not_stop_the_count(self):
        path = self.transcript(self.said("two words") + self.said("never finished")[:60])
        self.assertEqual(runner.words_written(path), 2)
        self.assertEqual(runner.models_used([path]), [walls.MODEL])

    def test_a_model_without_a_price_is_still_named(self):
        path = self.transcript(self.said("a") + self.said("b", "claude-mystery-9"))
        self.assertEqual(runner.models_used([path]), ["claude-mystery-9", walls.MODEL])

    def test_members_of_open_and_closed_teams_are_counted(self):
        self.assertEqual(runner.members_launched(self.d), 0)
        for where, states in (("teams/open", ["started", "creating", "failed"]), ("archive/shut", ["removed", "removed"])):
            os.makedirs(os.path.join(self.d, where))
            db = sqlite3.connect(os.path.join(self.d, where, "team.db"))
            db.execute("CREATE TABLE members (role TEXT, session_id TEXT, state TEXT)")
            db.executemany("INSERT INTO members VALUES (?, ?, ?)", [(str(n), None if s == "creating" else "s", s) for n, s in enumerate(states)])
            db.commit()
            db.close()
        self.assertEqual(runner.members_launched(self.d), 3)

    def test_a_silent_session_leaves_its_screen_and_its_api_errors(self):
        path = self.transcript(self.said("working") + "".join(json.dumps(o) + "\n" for o in (
            {"type": "system", "subtype": "api_error", "timestamp": "10:00", "error": {"message": "Connection error."}},
            {"type": "assistant", "isApiErrorMessage": True, "error": "rate_limit", "timestamp": "10:01", "message": {
                "model": "<synthetic>", "content": [{"type": "text", "text": "You've hit your limit"}]}})))
        errors = runner.api_errors(path)
        self.assertEqual(errors, ["10:00 retried: Connection error.", "10:01 rate_limit: You've hit your limit"])
        d = object.__new__(runner.Driver)  # no walls and no tmux: the session exists, and its turn ended long ago
        d.__dict__.update(w=types.SimpleNamespace(run_dir=self.d), log=lambda *_: None, check_limits=lambda: None, alive=lambda n: True,
                          stop_file=lambda n: path, send=lambda *a: None, screen=lambda n: "> _", transcript=lambda s: path)
        with mock.patch.object(runner, "IDLE_S", -1), mock.patch.object(runner.time, "sleep"), self.assertRaises(runner.WentSilent) as e:
            d.wait("builder", "s", os.path.join(self.d, "never"))
        result = self.run_task(e.exception)
        self.assertEqual((result["end"], result["last_screen"], result["api_errors"]), ("silent", "> _", errors))

    def test_how_a_run_ended_is_recorded(self):
        for error, end in ((None, "finished"), (runner.LimitReached("time limit reached"), "limit"), (runner.RunEnded("session lead is gone"), "technical")):
            result = self.run_task(error)
            self.assertEqual(result["end"], end)
            self.assertEqual(result["ended"], str(error or "finished"))
            self.assertEqual((result["models"], result["members"]), ([walls.MODEL], 0))
            self.assertIn("its lead launched no member", runcheck.of_result(result))

    def test_a_session_run_counts_as_reviewed_only_after_its_review(self):
        self.assertEqual(runcheck.of_result(self.run_task(None, "session")), ["its reviewer did no review"])

    def run_task(self, error, setup="team"):
        """run_task with the clone, the walls and the sessions taken away. The transcript ends in half a line."""
        root = tempfile.mkdtemp(dir=self.d)
        run_dir = os.path.join(root, "bn1")

        def clone(args):
            os.makedirs(os.path.join(run_dir, "clone", ".git", "info"))
            projects = os.path.join(run_dir, "box", "claude", "projects", "p")
            os.makedirs(projects)
            with open(os.path.join(projects, "lead.jsonl"), "w") as f:
                f.write(self.said("two words") + self.said("never finished")[:60])
            with open(os.path.join(run_dir, "run.json"), "w") as f:
                json.dump({"parent": "abc"}, f)
            return 0

        def sessions(d, task, brief, rules, info):
            info["main"] = "lead"
            if error:
                raise error

        brief = os.path.join(root, "brief.md")
        with open(brief, "w") as f:
            f.write("b")
        fake = types.SimpleNamespace(run_dir=run_dir, box=os.path.join(run_dir, "box"), env={"TEAMWIRE_HOME": os.path.join(run_dir, "box", "twhome")},
                                     run=lambda *a, **k: types.SimpleNamespace(returncode=0, stdout="", stderr=""))
        with mock.patch.object(runner.clonemod, "main", clone), mock.patch.object(runner.common, "git", return_value=""), \
                mock.patch.object(runner.taskfile, "load", return_value={"task": "cart", "setup": None}), \
                mock.patch.object(runner.walls, "Walls", return_value=contextlib.nullcontext(fake)), \
                mock.patch.object(runner, "run_" + setup, sessions):
            runner.run_task(setup, "task.json", brief, root, 45, 6, log=lambda *_: None)
        with open(os.path.join(run_dir, "result.json")) as f:
            return json.load(f)


if __name__ == "__main__":
    unittest.main()
