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

    def test_markdown_around_the_verdict_changes_nothing(self):
        for line in ("**VERDICT: clean**", "# VERDICT: clean", "`VERDICT: clean`", "**VERDICT:** clean", "Verdict: clean.", "\n> VERDICT: clean"):
            turns, info = self.session(*[line] * 5)
            self.assertEqual((turns, info["reviewed"]), (["build", "review-1"], True), line)
        turns, info = self.session(*["**VERDICT: fix**"] * 5)
        self.assertEqual((turns[-1], info["reviewed"]), ("fix-2", True))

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

    def test_a_usage_record_without_a_model_does_not_lose_the_result(self):
        result = self.run_task(None, more=lambda _: {"odd": [self.said("x", None)]})
        self.assertEqual(result["models"], ["a model that the transcript does not name", walls.MODEL])

    def test_members_of_open_and_closed_teams_are_counted(self):
        self.assertEqual(runner.members_launched(self.d), 0)
        for where, states in (("teams/open", ["started", "creating", "failed"]), ("archive/shut", ["removed", "removed"])):
            os.makedirs(os.path.join(self.d, where))
            db = sqlite3.connect(os.path.join(self.d, where, "team.db"))
            db.execute("CREATE TABLE members (role TEXT, session_id TEXT, state TEXT)")
            db.execute("CREATE TABLE events (seq INTEGER PRIMARY KEY, type TEXT, data TEXT)")
            db.executemany("INSERT INTO members VALUES (?, ?, ?)", [(str(n), None if s == "creating" else "s", s) for n, s in enumerate(states)])
            db.commit()
            db.close()
        self.assertEqual(runner.members_launched(self.d), 3)

    # ---------- waiting for a session, without tmux ----------

    LIMIT = {"type": "assistant", "isApiErrorMessage": True, "error": "rate_limit", "timestamp": "10:01",
             "message": {"model": "<synthetic>", "content": [{"type": "text", "text": "You've hit your limit"}]}}

    def driver(self, panes=("s",), **changes):
        """A driver whose sessions exist only as a list of panes. The box and teamwire's folder are real."""
        box = os.path.join(self.d, "box")
        os.makedirs(os.path.join(box, "ctl", "turns"), exist_ok=True)
        d = object.__new__(runner.Driver)
        w = types.SimpleNamespace(run_dir=self.d, box=box, env={"TEAMWIRE_HOME": os.path.join(self.d, "twhome")})
        d.__dict__.update(dict(dict(w=w, ctl=os.path.join(box, "ctl"), log=lambda *_: None, check_limits=lambda: None, send=lambda *a: None,
                                    pane=lambda sid: "%1" if sid in panes else None, screen=lambda sid: "> _ of " + sid), **changes))
        return d

    def write(self, name, *records):
        """A transcript of the run."""
        folder = os.path.join(self.d, "box", "claude", "projects", "p")
        os.makedirs(folder, exist_ok=True)
        with open(os.path.join(folder, name + ".jsonl"), "w") as f:
            f.write("".join(r if isinstance(r, str) else json.dumps(r) + "\n" for r in records))
        return os.path.join(folder, name + ".jsonl")

    def ended_turn(self, d, sid, at):
        path = walls.turn_marker(d.w.box, sid)
        open(path, "w").close()
        os.utime(path, (at, at))

    def adopted(self, *pairs):
        folder = os.path.join(self.d, "twhome", "teams", "t")
        os.makedirs(folder)
        db = sqlite3.connect(os.path.join(folder, "team.db"))
        db.execute("CREATE TABLE events (seq INTEGER PRIMARY KEY, type TEXT, data TEXT)")
        db.execute("CREATE TABLE members (role TEXT, session_id TEXT, state TEXT)")
        db.executemany("INSERT INTO events (type, data) VALUES ('team.lead_adopted', ?)",
                       [(json.dumps({"old_session": a, "new_session": b}),) for a, b in pairs])
        db.commit()
        db.close()

    def silent(self, d, sid):
        with mock.patch.object(runner, "IDLE_S", -1), mock.patch.object(runner.time, "sleep"), self.assertRaises(runner.RunEnded) as e:
            d.wait("lead", sid, os.path.join(self.d, "never"))
        return e.exception

    def test_a_silent_session_leaves_its_screen(self):
        d = self.driver()
        self.ended_turn(d, "s", 1)
        error = self.silent(d, "s")
        self.assertIsInstance(error, runner.WentSilent)
        result = self.run_task(error)
        self.assertEqual((result["end"], result["last_screen"]), ("silent", "> _ of s"))

    def test_the_run_waits_for_the_end_of_the_turn_that_wrote_the_last_file(self):
        d, done = self.driver(), os.path.join(self.d, "done")
        open(done, "w").close()
        self.ended_turn(d, "s", os.path.getmtime(done) - 60)  # the lead waited for a member, one minute before
        looks = []

        def sleep(_):
            looks.append(1)
            if len(looks) == 3:
                self.ended_turn(d, "s", os.path.getmtime(done) + 1)

        with mock.patch.object(runner.time, "sleep", sleep):
            d.wait("lead", "s", done)
        self.assertEqual(len(looks), 3)

    def test_a_new_lead_that_goes_silent_is_silent_and_not_gone(self):
        self.adopted(("old", "middle"), ("middle", "new"))
        d = self.driver(panes=("new",))
        self.ended_turn(d, "new", 1)
        error = self.silent(d, "old")
        self.assertIsInstance(error, runner.WentSilent, error)
        self.assertEqual(error.screen, "> _ of new")

    def test_a_lead_that_is_gone_without_a_follower_is_gone(self):
        error = self.silent(self.driver(panes=()), "old")
        self.assertNotIsInstance(error, runner.WentSilent)
        self.assertIn("is gone", str(error))

    def test_the_words_of_every_lead_are_counted(self):
        def more(run_dir):
            self.adopted(("lead", "new"))
            os.makedirs(os.path.join(run_dir, "box", "twhome"))
            os.rename(os.path.join(self.d, "twhome", "teams"), os.path.join(run_dir, "box", "twhome", "teams"))
            return {"new": [self.said("three more words")], "member": [self.said("not for the user at all")]}

        self.assertEqual(self.run_task(None, more=more)["words_to_user"], 2 + 3)

    def test_the_errors_of_every_session_are_kept_however_the_run_ends(self):
        retried = {"type": "system", "subtype": "api_error", "timestamp": "10:00", "error": {"message": "Connection error."}}
        want = ["10:00 member retried: Connection error.", "10:01 member rate_limit: You've hit your limit"]
        for error in (None, runner.LimitReached("time limit reached"), runner.RunEnded("gone"), runner.WentSilent("silent", "> _")):
            result = self.run_task(error, more=lambda _: {"member": [self.said("hi"), retried, self.LIMIT]})
            self.assertEqual(result.get("api_errors"), want, error)

    def test_an_answer_on_another_model_ends_the_run_at_the_next_look(self):
        d = self.driver(prices=runner.common.load_prices(), deadline=runner.time.time() + 99, next_price=0.0, shown=0, cap=99.0, one_model=True)
        del d.check_limits  # the real one
        self.write("lead", self.said("a"))
        d.check_limits()
        self.assertLessEqual(d.next_price - runner.time.time(), 60)
        self.write("member", self.said("b"), self.said("c", "claude-opus-4-8"))
        d.next_price = 0.0
        with self.assertRaisesRegex(runner.RunEnded, "another model, claude-opus-4-8: claude/projects/p/member.jsonl") as e:
            d.check_limits()
        self.assertNotIsInstance(e.exception, runner.LimitReached)
        d.one_model = False  # the search of walltest.py may go on
        d.check_limits()

    def test_run_task_asks_for_one_model(self):
        with mock.patch.object(runner, "Driver", side_effect=RuntimeError) as made, self.assertRaises(RuntimeError):
            self.run_task(None)
        self.assertTrue(made.call_args[1].get("one_model"))

    # ---------- the first screen ----------

    LINE = "\u2500" * 60
    BOX = "\n Claude Code v2.1.358\n\n%s\n\u276f %%s\n%s\n  \u23f5\u23f5 bypass permissions on (shift+tab to cycle)\n" % (LINE, LINE)

    def test_the_input_box_is_told_from_a_question(self):
        for text in ("", 'Try "refactor <filepath>"'):
            self.assertTrue(runner.at_prompt(self.BOX % text))
        for question in ("New MCP server found in .mcp.json\n\n \u276f 1. Use this server\n   2. Continue without it\n\n Enter to confirm",
                         " Do you trust this folder?\n \u276f No, exit\n   Yes, I trust this folder\n\n Enter to confirm \u00b7 Esc to cancel",
                         "%s\n Pick one\n \u276f 1. Yes\n%s\n   2. No" % (self.LINE, self.LINE), "loading"):
            self.assertFalse(runner.at_prompt(question), question)
            self.assertFalse(question != "loading" and runner.at_prompt(question + "\n" + self.BOX % ""), "a question above the box")

    def test_a_question_at_the_start_ends_the_run_and_shows_the_screen(self):
        question = "New MCP server found\n \u276f 1. Use this server\n   2. No"
        d = self.driver(claude="claude", socket="x", tmux=lambda *a, **k: "", screen=lambda sid: question)
        with mock.patch.object(runner.time, "sleep"), self.assertRaises(runner.RunEnded) as e:
            d.start("builder", patience_s=0.05)
        self.assertIn(question, str(e.exception))

    def test_how_a_run_ended_is_recorded(self):
        for error, end in ((None, "finished"), (runner.LimitReached("time limit reached"), "limit"), (runner.RunEnded("session lead is gone"), "technical")):
            result = self.run_task(error)
            self.assertEqual(result["end"], end)
            self.assertEqual(result["ended"], str(error or "finished"))
            self.assertEqual((result["models"], result["members"]), ([walls.MODEL], 0))
            self.assertIn("its lead launched no member", runcheck.of_result(result))

    def test_a_session_run_counts_as_reviewed_only_after_its_review(self):
        self.assertEqual(runcheck.of_result(self.run_task(None, "session")), ["its reviewer did no review"])

    def run_task(self, error, setup="team", more=lambda run_dir: {}):
        """run_task with the clone, the walls and the sessions taken away. The transcript ends in half a line.
        `more(run_dir)` gives further transcripts, by session."""
        root = tempfile.mkdtemp(dir=self.d)
        run_dir = os.path.join(root, "bn1")

        def clone(args):
            os.makedirs(os.path.join(run_dir, "clone", ".git", "info"))
            projects = os.path.join(run_dir, "box", "claude", "projects", "p")
            os.makedirs(projects)
            with open(os.path.join(projects, "lead.jsonl"), "w") as f:
                f.write(self.said("two words") + self.said("never finished")[:60])
            for sid, records in more(run_dir).items():
                with open(os.path.join(projects, sid + ".jsonl"), "w") as f:
                    f.write("".join(r if isinstance(r, str) else json.dumps(r) + "\n" for r in records))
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
