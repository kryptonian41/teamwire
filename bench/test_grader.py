import concurrent.futures
import json
import os
import subprocess
import sys
import tempfile
import unittest

import gittest as g
import grader
import pack

HERE = os.path.dirname(os.path.abspath(__file__))
CLAIM = {"diff": "abc", "file": "cart.py", "line": 3, "title": "wrong total", "fails_when": "empty", "result": "it stops", "checked": "ran"}


class Shop:
    """An invented shop, its task file and the key of its real change."""

    def __init__(self, folder):
        self.d = os.path.realpath(folder)
        self.repo = g.init(os.path.join(self.d, "shop"))
        self.base = g.commit(self.repo, {"cart.py": "total = 0\n", "old.md": "Notes\nwritten with teamwire\n"})
        self.target = g.commit(self.repo, {"cart.py": "total = 1\n"}, msg="SECRET-7 real")
        self.write("task.json", {"task": "cart", "repo": self.repo, "base": self.base, "target": self.target, "test_files": ["cart.py"],
                                 "test": "true", "size": "medium", "setup": "echo \"the setup sees [$OPENROUTER_API_KEY]\""})
        self.write("key.json", {"known_defect": None, "diffs": {"abc12": {"source": "real change", "run_dir": None}}})

    def run(self, name, files):
        """The folder of a finished run that made this change."""
        run_dir = self.path(name)
        clone = os.path.join(run_dir, "clone")
        g.git(self.d, "clone", "-q", self.repo, clone)
        g.git(clone, "checkout", "-q", "-b", "bench", self.base)
        g.commit(clone, files)
        with open(os.path.join(run_dir, "run.json"), "w") as f:
            json.dump({"parent": self.base}, f)
        return run_dir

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

    PI = {"pi-good": "good", "pi-empty": "empty", "pi-nothing": "nothing", "pi-refusal": "refusal", "pi-death": "death", "pi-model": "model", "pi-spent": "spent",
          "pi-key": "key", "pi-keylimit": "keylimit", "pi-keyrefused": "keyrefused"}
    CALLS.update({"key": ("key",), "keylimit": ("key, then wait",), "keyrefused": ("key, rehearse no login",)})
    LIMITS["keylimit"] = ("--cap-usd", "5", "--max-minutes", "0.1")
    CALLS["many"] = ("many",)
    CALLER = {"OPENROUTER_API_KEY": "the-callers-own-key"}  # a rehearsal must not pass it on

    @classmethod
    def setUpClass(cls):
        d = tempfile.TemporaryDirectory()
        cls.addClassCleanup(d.cleanup)
        cls.shop = Shop(d.name)
        with concurrent.futures.ThreadPoolExecutor(6) as pool:
            calls = {}
            for name, (who, call) in dict({n: ("claude", n) for n in cls.CALLS}, **{n: ("pi", c) for n, c in cls.PI.items()}).items():
                limit = {"limit": cls.LIMITS[call]} if call in cls.LIMITS else {}
                calls[name] = pool.submit(cls.shop.grade, name, *cls.CALLS[call], who=who, env=cls.CALLER, **limit)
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

    def test_the_first_six_claims_count_and_the_output_says_how_many_were_cut(self):
        self.check("many", 0, "finished", 6, "finished, 6 claims (3 more were cut)")
        self.assertEqual([c["title"] for c in self.got["many"][2]], ["defect %d" % n for n in range(1, 7)])
        self.assertEqual((self.got["many"][3]["cut"], self.got["good"][3]["cut"]), (3, 0))
        self.assertNotIn("cut", self.got["good"][1])

    def test_the_second_grader_ends_in_the_same_three_ways(self):
        self.check("pi-good", 0, "finished", 1, "finished, 1 claim")
        self.check("pi-empty", 0, "finished", 0, "finished, no serious defect found")
        self.check("pi-spent", 0, "limit", 1, "reached its limit (spending limit: $400.00 of $5.00), 1 claim")
        self.check("pi-nothing", 1, "no answer", None, "NO ANSWER: it saved no list")
        self.check("pi-death", 1, "no answer", None, "NO ANSWER: the session ended with exit code 3")
        self.check("pi-refusal", 1, "no answer", None, "NO ANSWER: its last message ended with `error`, not with `stop`: I cannot help with that.")
        self.check("pi-model", 1, "no answer", None, "NO ANSWER: another model answered: claude-opus-4-8")

    def test_both_graders_are_paid_at_list_price(self):
        self.assertEqual(self.got["good"][3]["usd"], 1.0)  # 250,000 tokens at $4
        self.assertEqual(self.got["pi-good"][3]["usd"], 2.0)  # at $8; the provider says it charged $0.01

    def test_the_key_is_in_no_file_after_the_session_and_the_output_says_that_it_was(self):
        for name, end in (("pi-key", "finished"), ("pi-keylimit", "limit")):
            _, text, saved, result = self.got[name]
            self.assertEqual((result["end"], saved[0]["result"]), (end, "it prints [key removed]"), text)
            self.assertIn("the key was in 4 files of the session, and is replaced there: ", text)
            for file in ("clone/notes.txt", "box/ctl/claims.json", "box/pi/sessions/stand-in.jsonl", "session.log"):
                self.assertIn(file, text)
                with open(os.path.join(result["run_dir"], file)) as f:
                    self.assertIn("[key removed]", f.read())
            left = subprocess.run(["grep", "-rl", grader.REHEARSAL_KEY, result["run_dir"], self.shop.path(name)], stdout=subprocess.PIPE).stdout
            self.assertEqual((left, grader.REHEARSAL_KEY in text), (b"", False))
        self.assertIn("the key was in no file of the session", self.got["pi-good"][1])
        for words in (self.got["pi-keyrefused"][1], self.got["pi-keyrefused"][3]["ended"]):  # an error of the provider that names the key
            self.assertIn("Your login has expired, key [key removed]", words)

    def test_only_the_second_grader_gets_a_key_and_no_setup_command_does(self):
        self.assertEqual(self.got["key"][2][0]["result"], "it prints None")
        self.assertEqual(self.got["pi-key"][2][0]["title"], "a key of %d letters" % len(grader.REHEARSAL_KEY))  # and not the caller's
        for name in ("pi-good", "good"):
            with open(os.path.join(self.got[name][3]["run_dir"], "setup.log")) as f:
                self.assertEqual(f.read(), "the setup sees []\n")
        for name, (_, text, _, _) in self.got.items():
            self.assertNotIn("the-callers-own-key", text, name)

    def test_without_a_key_nothing_starts(self):
        env = {k: v for k, v in os.environ.items() if k != "OPENROUTER_API_KEY"}
        p = self.shop.path
        r = subprocess.run([sys.executable, os.path.join(HERE, "grader.py"), "pi", "--task-file", p("task.json"), "--brief", p("good.md"), "--key", p("key.json"),
                            "--root", p("never"), "--out", p("never-out"), "--cap-usd", "0", "--max-minutes", "0"], env=env,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT, universal_newlines=True)
        self.assertEqual((r.returncode, os.path.exists(p("never"))), (1, False), r.stdout)
        self.assertIn("OPENROUTER_API_KEY", r.stdout)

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


class Blind(unittest.TestCase):
    """A grader sees the raw code of a run. So the change of a run must not name its setup."""

    @classmethod
    def setUpClass(cls):
        d = tempfile.TemporaryDirectory()
        cls.addClassCleanup(d.cleanup)
        cls.shop = Shop(d.name)

    def test_a_run_that_names_its_setup_is_stopped_before_the_session_with_the_lines(self):
        run = self.shop.run("bnaaa111", {"cart.py": "total = 1  # found by tw_shop_reviewer\n", "notes.md": "A plain line.\nBuilt with Teamwire.\n"})
        clean = self.shop.run("bnbbb222", {"cart.py": "total = 2  # a team of two reviewed it\n"})
        self.shop.write("key.json", {"known_defect": None, "diffs": {"abc12": {"source": "team", "run_dir": run}, "def34": {"source": "session", "run_dir": clean}}})
        code, text, saved, result = self.shop.grade("named", "nothing special", "--diff", "abc12")
        self.assertEqual((code, saved, result), (1, None, None))
        for line in ("cart.py: total = 1  # found by tw_shop_reviewer", "notes.md: Built with Teamwire."):
            self.assertIn(line, text)
        self.assertNotIn("A plain line", text)
        self.assertFalse(os.path.exists(self.shop.path("runs")))
        code, text, _, _ = self.shop.grade("clean", "nothing special", "--diff", "def34")
        self.assertEqual(code, 0, text)
        self.assertIn("claude on def34: finished", text)

    def test_every_added_line_and_file_name_is_searched_and_no_other_line(self):
        run = self.shop.run("bnccc333", {"cart.py": "total = 0\npath = '%s/x'\n" % self.shop.path("bnccc333/clone"), "tw_shop_writer.py": "a = 1\n",
                                         "yarn.lock": "teamwire 1\n", "b.md": "see .worktrees/shop-writer\nsee bnccc333\n", "old.md": "Notes\n"})
        g.commit(self.shop.path("bnccc333/clone"), {"TASK.md": "for tw_shop_writer\n"})  # the graded change leaves this file out
        self.assertEqual(sorted(pack.setup_lines(run)), sorted([
            "cart.py: path = '%s/x'" % self.shop.path("bnccc333/clone"), "the file name tw_shop_writer.py", "yarn.lock: teamwire 1",
            "b.md: see .worktrees/shop-writer", "b.md: see bnccc333"]))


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
