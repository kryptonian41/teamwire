import concurrent.futures
import contextlib
import io
import json
import os
import subprocess
import tempfile
import types
import unittest
from unittest import mock

import gittest as g
import prove

CHECK = "grep -q 'total = 1' cart.py"


class Judge(unittest.TestCase):
    """The judge on a small clone. The commands of the proofs run for real, without the walls."""

    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.d = os.path.realpath(d.name)
        self.clone = g.init(os.path.join(self.d, "clone"))
        g.git(self.clone, "checkout", "-q", "-b", "bench")
        self.graded = g.commit(self.clone, {"cart.py": "total = 0\n"})
        self.w = types.SimpleNamespace(run_dir=self.d, run=lambda args, **kw: subprocess.run(args, cwd=self.clone, **kw))

    def judge(self, command="sh proof.sh", ended="finished"):
        return prove.judge(self.w, self.graded, command, self.d, ended)

    def commits(self, proof=CHECK, fix="total = 1\n", **more):
        g.commit(self.clone, dict({"proof.sh": proof + "\n"}, **more.get("with_proof", {})))
        g.commit(self.clone, dict({"cart.py": fix}, **more.get("with_fix", {})))

    def refused(self, reason, **kw):
        verdict, why = self.judge(**kw)
        self.assertEqual(verdict, "not proven", why)
        self.assertIn(reason, why)

    def test_a_proof_that_fails_before_the_fix_and_passes_after_it_fits(self):
        self.commits()
        self.assertEqual(self.judge()[0], "fits")

    def test_a_proof_that_passes_on_the_graded_change_is_refused(self):
        self.commits(proof="true")
        self.refused("passes on the graded change")

    def test_a_proof_that_its_own_fix_cannot_satisfy_is_refused(self):
        self.commits(proof="false")
        self.refused("still fails after the fix")

    def test_a_proof_that_does_not_run_is_refused(self):
        self.commits()
        self.refused("did not run", command="no-such-program")

    def test_a_proof_that_changes_the_graded_change_is_refused(self):
        self.commits(with_proof={"cart.py": "total = 9\n"})
        self.refused("changes a file of the graded change")

    def test_a_fix_that_changes_the_proof_is_refused(self):
        self.commits(with_fix={"proof.sh": "true\n"})
        self.refused("the fix changes the proof")

    def test_a_session_that_worked_and_proved_nothing_is_not_proven(self):
        self.refused("no proof")
        g.commit(self.clone, {"proof.sh": "false\n"})
        self.refused("1 commits")

    def test_a_session_that_did_not_finish_gives_no_answer_whatever_it_left(self):
        for ended in ("session prover ended at its start", "session prover is gone", "spending limit reached: $5.10 of $5.00",
                      "time limit reached", "session prover did not take the message"):
            self.assertEqual(self.judge(ended=ended), ("no answer", ended))
        self.commits()
        self.assertEqual(self.judge(ended="time limit reached")[0], "no answer")


class GradedClone(unittest.TestCase):
    """The code that a prover and a grader get, for the real change and for a run."""

    @classmethod
    def setUpClass(cls):
        d = tempfile.TemporaryDirectory()
        cls.addClassCleanup(d.cleanup)
        cls.d = os.path.realpath(d.name)
        cls.repo = g.init(os.path.join(cls.d, "shop"))
        base = g.commit(cls.repo, {"cart.py": "total = 0\n"})
        g.commit(cls.repo, {"cart.py": "total = 1\n"}, msg="SECRET-7 one")
        target = g.commit(cls.repo, {"voucher.py": "v = 2\n"}, msg="SECRET-8 two")
        cls.task_file = os.path.join(cls.d, "task.json")
        with open(cls.task_file, "w") as f:
            json.dump({"task": "cart", "repo": cls.repo, "base": base, "target": target, "test_files": ["cart.py"], "test": "true", "size": "medium"}, f)
        cls.run_dir = os.path.join(cls.d, "bnaaa111")
        g.git(cls.d, "clone", "-q", cls.repo, os.path.join(cls.run_dir, "clone"))
        g.git(os.path.join(cls.run_dir, "clone"), "checkout", "-q", "-b", "bench", base)
        g.commit(os.path.join(cls.run_dir, "clone"), {"cart.py": "total = 11\n", "TASK.md": "a member's brief\n"}, msg="by tw_shop_writer")
        with open(os.path.join(cls.run_dir, "run.json"), "w") as f:
            json.dump({"parent": base}, f)

    def graded(self, source):
        """(the clone, the commit that prove.py names as the graded one)"""
        with contextlib.redirect_stdout(io.StringIO()):
            run_dir, commit = prove.graded_clone(prove.taskfile.load(self.task_file), self.task_file, source, os.path.join(self.d, "runs"), "grader")
        return os.path.join(run_dir, "clone"), commit

    def check(self, source, files):
        clone, commit = self.graded(source)
        self.assertEqual(g.git(clone, "rev-parse", "bench", "HEAD").split(), [commit, commit])
        self.assertEqual(g.git(clone, "log", "--format=%an %s", "-1"), "bench Make the change")
        self.assertEqual(g.git(clone, "rev-list", "--count", "bench"), "2")  # the start commit and the change
        self.assertEqual({n: open(os.path.join(clone, n)).read() for n in os.listdir(clone) if n != ".git"}, files)
        self.assertNotIn("SECRET", g.git(clone, "log", "--all", "--format=%B"))

    def test_the_real_change_is_one_commit_with_neutral_words(self):
        self.check({"source": "real change", "run_dir": None}, {"cart.py": "total = 1\n", "voucher.py": "v = 2\n"})

    def test_the_change_of_a_run_is_one_commit_with_neutral_words(self):
        self.check({"source": "team", "run_dir": self.run_dir}, {"cart.py": "total = 11\n"})

    def test_two_that_start_at_the_same_time_get_a_folder_each(self):
        with concurrent.futures.ThreadPoolExecutor(2) as pool:
            started = [pool.submit(self.graded, {"source": "real change", "run_dir": None}) for _ in range(2)]
        self.assertEqual([s.exception() for s in started], [None, None])
        self.assertEqual(len({s.result()[0] for s in started}), 2)


class Prove(unittest.TestCase):
    """The counting, with the session taken away: each call of prove() takes the next verdict."""

    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.d = os.path.realpath(d.name)
        claim = lambda diff, title: {"diff": diff, "file": "cart.py", "line": 12, "title": title, "fails_when": "empty", "result": "wrong"}
        self.write("claude.json", [claim("aaa", "wrong total"), claim("bbb", "lost item")])
        self.write("other.json", [claim("aaa", "the total is off")])
        self.write("key.json", {"known_defect": None, "diffs": {"aaa": {"source": "team", "run_dir": None}, "bbb": {"source": "session", "run_dir": None}}})
        self.write("brief.md", "b")
        self.write("groups.json", [["claude-1", "other-1"]])

    def write(self, name, value):
        with open(os.path.join(self.d, name), "w") as f:
            json.dump(value, f)

    def call(self, *verdicts, usd=1.0):
        """(exit code, printed text, the claims of each started session)."""
        started, left = [], list(verdicts)

        def session(task, task_file, brief, claims, *_):
            started.append([c["title"] for c in claims])
            return {"verdict": left.pop(0) if left else "not proven", "reason": "why", "usd": usd}

        p = lambda n: os.path.join(self.d, n)
        with mock.patch.object(prove, "prove", session), mock.patch.object(prove.taskfile, "load", return_value={}), \
                contextlib.redirect_stdout(io.StringIO()) as out:
            code = prove.main(["--task-file", "t", "--brief", p("brief.md"), "--key", p("key.json"), "--claims", p("claude.json"),
                               "--claims", p("other.json"), "--groups", p("groups.json"), "--root", p("runs"), "--out", p("proofs"), "--cap-usd", "5"])
        self.assertEqual(left, [])
        return code, out.getvalue(), started

    def rule(self, defect, text):
        with open(os.path.join(self.d, "proofs", defect, "ruling.txt"), "w") as f:
            f.write(text + "\n")

    def test_a_defect_that_two_claims_name_gets_one_session_and_counts_once(self):
        _, text, started = self.call("not proven", "not proven")
        self.assertEqual(started, [["wrong total", "the total is off"], ["lost item"]])
        self.assertIn("team: 1 defects claimed", text)
        self.assertIn("claude-1 + other-1", text)

    def test_the_groups_must_fit_the_claims(self):
        for groups, word in (([["claude-1", "other-7"]], "no such claim"), ([["claude-1", "claude-2"]], "different diffs"),
                             ([["claude-1", "other-1"], ["other-1"]], "two groups")):
            self.write("groups.json", groups)
            with self.assertRaisesRegex(SystemExit, word):
                self.call()

    def test_groups_that_change_after_the_proof_are_refused(self):
        self.call("fits", "fits")
        self.write("groups.json", [])
        with self.assertRaisesRegex(SystemExit, "other claims"):
            self.call()

    def test_no_answer_is_its_own_verdict_fails_the_call_and_is_tried_again(self):
        code, text, _ = self.call("no answer", "not proven")
        self.assertEqual(code, 1)
        self.assertIn("team: 1 defects claimed, 0 proven, 0 wait for a reader, 0 not proven, 1 no answer", text)
        self.assertIn("no answer: wrong total (why)", text)
        code, text, started = self.call("fits")
        self.assertEqual((code, started), (0, [["wrong total", "the total is off"]]))
        self.assertIn("price of the proofs: $3.00", text)  # both tries, and the other defect

    def test_a_proof_counts_only_after_a_reader_confirmed_it(self):
        code, text, _ = self.call("fits", "fits")
        self.assertEqual(code, 0)
        self.assertIn("team: 1 defects claimed, 0 proven, 1 wait for a reader", text)
        self.rule("claude-1", "yes: the total is wrong for an empty cart, and the brief asks for 0")
        self.rule("claude-2", "no: the test fails on a missing import")
        _, text, started = self.call()
        self.assertEqual(started, [])
        self.assertIn("team: 1 defects claimed, 1 proven, 0 wait for a reader, 0 not proven", text)
        self.assertIn("session: 1 defects claimed, 0 proven, 0 wait for a reader, 1 not proven", text)
        self.assertIn("the test fails on a missing import", text)

    def test_the_list_for_the_reader_names_every_claim_and_no_setup(self):
        with contextlib.redirect_stdout(io.StringIO()) as out:
            self.assertEqual(prove.main(["--list", "--claims", os.path.join(self.d, "claude.json"), "--claims", os.path.join(self.d, "other.json")]), 0)
        for word in ("claude-1, about diff aaa", "claude-2, about diff bbb", "other-1, about diff aaa", "the total is off"):
            self.assertIn(word, out.getvalue())
        self.assertNotRegex(out.getvalue(), r"team|session|real change")

    def test_the_session_reads_every_description_of_its_defect(self):
        text = prove.claim_text([{"title": "wrong total"}, {"title": "the total is off", "line": 3}])
        for word in ("2 descriptions of the same defect", "wrong total", "the total is off", "line 3", "not given"):
            self.assertIn(word, text)


if __name__ == "__main__":
    unittest.main()
