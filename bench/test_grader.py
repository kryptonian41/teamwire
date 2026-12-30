import concurrent.futures
import json
import os
import subprocess
import sys
import tempfile
import unittest

import gittest as g
import grader

HERE = os.path.dirname(os.path.abspath(__file__))
CLAIM = {"diff": "abc", "file": "cart.py", "line": 3, "title": "wrong total", "fails_when": "empty", "result": "it stops", "checked": "ran"}


class Shop:
    """An invented shop, its task file and the key of its real change."""

    def __init__(self, folder):
        self.d = os.path.realpath(folder)
        self.repo = g.init(os.path.join(self.d, "shop"))
        self.base = g.commit(self.repo, {"cart.py": "total = 0\n"})
        self.target = g.commit(self.repo, {"cart.py": "total = 1\n"}, msg="SECRET-7 real")
        self.write("task.json", {"task": "cart", "repo": self.repo, "base": self.base, "target": self.target, "test_files": ["cart.py"],
                                 "test": "true", "size": "medium"})
        self.write("key.json", {"known_defect": None, "diffs": {"abc12": {"source": "real change", "run_dir": None}}})

    def path(self, name):
        return os.path.join(self.d, name)

    def write(self, name, value):
        with open(self.path(name), "w") as f:
            f.write(value if isinstance(value, str) else json.dumps(value))

    def grade(self, name, brief, *flags, who="claude", env=None, limit=("--cap-usd", "5", "--max-minutes", "5")):
        """One call at the command line, with the stand-in: (exit code, printed text, claims or None, result or None)"""
        self.write(name + ".md", "Add up the cart. rehearse %s.\n" % brief)
        out = self.path(name)
        r = subprocess.run([sys.executable, os.path.join(HERE, "grader.py"), who, "--rehearse", "--task-file", self.path("task.json"),
                            "--brief", self.path(name + ".md"), "--key", self.path("key.json"), "--root", self.path("runs"), "--out", out, *limit, *flags],
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT, universal_newlines=True, env=dict(os.environ, **env or {}))
        found = {}
        for n in os.listdir(out) if os.path.isdir(out) else []:
            with open(os.path.join(out, n)) as f:
                found[n] = json.load(f)
        file = "rehearsed-%s-abc12" % who
        return r.returncode, r.stdout, found.get(file + ".json"), found.get(file + ".result.json")


class CommandLine(unittest.TestCase):
    """Whole calls with the stand-in, inside the real walls. They run at the same time, as two graders do."""

    CALLS = {
        "good": ("nothing special",), "empty": ("empty",), "nothing": ("nothing saved",), "broken": ("broken list",), "death": ("death",),
        "refusal": ("refusal",), "login": ("no login",), "spent": ("wait and spend",), "half": ("half a line",), "early": ("nothing saved, rehearse wait",),
        "emptylimit": ("empty, rehearse wait",), "model": ("other model",)}
    LIMITS = {"spent": ("--cap-usd", "5", "--max-minutes", "5"), "half": ("--cap-usd", "5", "--max-minutes", "0.2"),
              "early": ("--cap-usd", "5", "--max-minutes", "0.05"), "emptylimit": ("--cap-usd", "5", "--max-minutes", "0.05")}

    @classmethod
    def setUpClass(cls):
        d = tempfile.TemporaryDirectory()
        cls.addClassCleanup(d.cleanup)
        cls.shop = Shop(d.name)
        with concurrent.futures.ThreadPoolExecutor(6) as pool:
            calls = {n: pool.submit(cls.shop.grade, n, *a, **({"limit": cls.LIMITS[n]} if n in cls.LIMITS else {})) for n, a in cls.CALLS.items()}
            cls.got = {n: c.result() for n, c in calls.items()}

    def check(self, name, code, end, claims, words):
        got_code, text, saved, result = self.got[name]
        self.assertEqual((got_code, (result or {}).get("end")), (code, end), text)
        self.assertEqual(None if saved is None else len(saved), claims, text)
        self.assertIn(words, text)

    def test_a_finished_session_leaves_its_claims_for_prove(self):
        self.check("good", 0, "finished", 1, "finished, 1 claim")
        (claim,) = self.got["good"][2]
        self.assertEqual((claim["diff"], claim["title"], claim["checked"]), ("abc12", "defect 1", "ran"))  # the id of the key, whatever the grader wrote

    def test_an_empty_list_from_a_finished_session_is_an_answer(self):
        self.check("empty", 0, "finished", 0, "finished, no serious defect found")

    def test_a_session_without_a_valid_list_gave_no_answer(self):
        self.check("nothing", 1, "no answer", None, "NO ANSWER: it saved no list")
        self.check("broken", 1, "no answer", None, "NO ANSWER: its list is no valid JSON")

    def test_a_session_that_died_or_was_refused_gave_no_answer_whatever_it_had_saved(self):
        self.check("death", 1, "no answer", None, "NO ANSWER: the session ended with exit code 3")
        self.check("login", 1, "no answer", None, "Your login has expired")
        self.check("refusal", 1, "no answer", None, "NO ANSWER: its last message ended with `refusal`, not with `end_turn`: I cannot help with that.")

    def test_a_session_that_another_model_answered_gave_no_answer(self):
        self.check("model", 1, "no answer", None, "NO ANSWER: another model answered: claude-opus-4-8")

    def test_a_session_at_its_limit_is_stopped_and_its_claims_count(self):
        self.check("spent", 0, "limit", 1, "reached its limit (spending limit: $100.00 of $5.00), 1 claim")
        self.check("half", 0, "limit", 2, "reached its limit (time limit: 0.2 minutes), 2 claims")  # the last whole list counts

    def test_a_session_at_its_limit_without_a_claim_gave_no_answer(self):
        self.check("early", 1, "no answer", None, "NO ANSWER: it reached its limit (time limit: 0.05 minutes) before it saved a claim")
        self.check("emptylimit", 1, "no answer", None, "before it saved a claim")

    def test_nothing_that_a_stopped_session_started_still_runs(self):
        with open(os.path.join(self.got["spent"][3]["run_dir"], "box", "ctl", "started.txt")) as f:
            pid = int(f.read())
        with self.assertRaises(ProcessLookupError):
            os.kill(pid, 0)

    def test_an_answer_is_paid_once_and_a_missing_one_is_tried_again(self):
        code, text, _, _ = self.shop.grade("good", "nothing special")
        self.assertEqual(code, 1)
        self.assertIn("is graded already", text)
        code, _, saved, result = self.shop.grade("death", "nothing special")
        self.assertEqual((code, len(saved), result["usd"], result["usd_all_tries"]), (0, 1, 1.0, 2.0))


class Ending(unittest.TestCase):
    """What the end of a session means. `stopped` is the limit that ended it."""

    def end(self, stopped=None, code=0, last=("end_turn", "done"), claims=(), wrong=None, others=()):
        return grader.ending(stopped, code, last, "end_turn", None if claims is None else list(claims), wrong, others)[0]

    def test_only_a_normal_last_message_and_a_valid_list_finish_a_session(self):
        self.assertEqual(self.end(), "finished")
        self.assertEqual(self.end(claims=[CLAIM]), "finished")
        for how in (dict(code=1), dict(code=-9), dict(last=("refusal", "no")), dict(last=("tool_use", "")), dict(last=None), dict(last=("max_tokens", "")),
                    dict(claims=None, wrong="it saved no list"), dict(others=["claude-opus-4-8"]), dict(others=["claude-opus-4-8"], stopped="time limit")):
            self.assertEqual(self.end(**dict({"claims": [CLAIM]}, **how)), "no answer", how)

    def test_a_limit_counts_only_with_a_claim(self):
        self.assertEqual(self.end("time limit", code=-15, last=("tool_use", ""), claims=[CLAIM]), "limit")
        self.assertEqual(self.end("time limit", code=-15, claims=[]), "no answer")
        self.assertEqual(self.end("time limit", code=-15, claims=None), "no answer")

    def test_a_list_is_valid_when_every_claim_says_what_fails(self):
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, "claims.json")
            for value, valid in (([], True), ([CLAIM], True), ([{k: v for k, v in CLAIM.items() if k not in ("line", "checked")}], True), ({}, False),
                                 ([dict(CLAIM, title="")], False), ([{k: v for k, v in CLAIM.items() if k != "fails_when"}], False), (["wrong total"], False),
                                 ([dict(CLAIM, result=None)], False)):
                with open(path, "w") as f:
                    json.dump(value, f)
                claims, wrong = grader.read_list(path)
                self.assertEqual((claims is not None, wrong is None), (valid, valid), value)
            self.assertEqual(grader.read_list(os.path.join(d, "none"))[0], None)


if __name__ == "__main__":
    unittest.main()
