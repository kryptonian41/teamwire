import contextlib
import io
import json
import os
import re
import tempfile
import unittest

import gittest as g
import pack
import taskfile


class Pack(unittest.TestCase):
    """Two runs and the real change of an invented shop. Every one of the three changes cart.py."""

    @classmethod
    def setUpClass(cls):
        d = tempfile.TemporaryDirectory()
        cls.addClassCleanup(d.cleanup)
        cls.shared = cls("build")
        cls.shared.build(os.path.realpath(d.name))

    def setUp(self):
        self.__dict__.update({k: v for k, v in self.shared.__dict__.items() if not k.startswith("_")})
        out = tempfile.TemporaryDirectory()
        self.addCleanup(out.cleanup)
        self.out = os.path.realpath(out.name)

    def build(self, root):
        self.root = root
        self.repo = g.init(os.path.join(self.root, "shop"))
        self.base = g.commit(self.repo, {"cart.py": "total = 0\n"})
        self.target = g.commit(self.repo, {"cart.py": "total = 1  # merged\n", "package-lock.json": '{"real": "lock"}\n'}, msg="SECRET-7 real")
        path = os.path.join(self.root, "task.json")
        with open(path, "w") as f:
            json.dump({"task": "cart", "repo": self.repo, "base": self.base, "target": self.target, "test_files": ["cart.py"],
                       "test": "true", "size": "medium", "defect": "wrong for an empty cart",
                       "repair": g.commit(self.repo, {"cart.py": "total = 2\n"})}, f)
        self.task = taskfile.load(path)
        self.session = self.run_dir("bnaaa111", "session", {"cart.py": "total = 11\n"})
        self.team = self.run_dir("bnbbb222", "team", {
            "cart.py": "total = 22  # found by tw_shop_reviewer\n",
            "notes.md": "Built with teamwire in %s/bnbbb222/clone/.worktrees/shop-writer.\n" % self.root, "TASK.md": "brief of a member\n"})

    def run_dir(self, name, setup, files):
        run = os.path.join(self.root, name)
        os.makedirs(run)
        clone = os.path.join(run, "clone")
        g.git(self.root, "clone", "-q", self.repo, clone)
        g.git(clone, "checkout", "-q", "-b", "bench", self.base)
        g.commit(clone, files)
        g.git(clone, "checkout", "-q", "-b", "unfinished")  # only the branch bench counts
        g.commit(clone, {"cart.py": "never on the branch\n"})
        with open(os.path.join(run, "run.json"), "w") as f:
            json.dump({"task": "cart", "setup": setup, "clone": clone, "parent": self.base, "base": self.base, "target": self.target}, f)
        g.ended(run, setup, self.target)
        return run

    def pack(self, seed=1, runs=None):
        out, key = os.path.join(self.out, "out%s" % seed), os.path.join(self.out, "key%s.json" % seed)
        pack.pack(self.task, "Add up the cart.\n", runs or [self.session, self.team], out, key, seed=seed)
        with open(key) as f:
            return out, json.load(f)

    def diffs(self, out):
        found = {}
        for n in sorted(os.listdir(out)):
            if n.startswith("diff-"):
                with open(os.path.join(out, n)) as f:
                    found[n[5:-3]] = f.read()
        return found

    def test_three_diffs_and_a_key_that_tells_them_apart(self):
        out, key = self.pack()
        diffs = self.diffs(out)
        self.assertEqual(sorted(v["source"] for v in key["diffs"].values()), ["real change", "session", "team"])
        self.assertEqual(set(key["diffs"]), set(diffs))
        want = {"session": "+total = 11", "team": "+total = 22", "real change": "+total = 1  # merged"}
        for i, v in key["diffs"].items():
            self.assertIn(want[v["source"]], diffs[i])
            self.assertIn("-total = 0", diffs[i])
            self.assertIn("Add up the cart.", diffs[i])
            self.assertNotIn("never on the branch", diffs[i])
        self.assertEqual(key["known_defect"], "wrong for an empty cart")

    def test_nothing_the_grader_reads_names_a_setup_or_a_source(self):
        out, _ = self.pack()
        text = "".join(open(os.path.join(out, n)).read() for n in self.read_names(out)) + " ".join(self.read_names(out))
        for word in (r"teamwire", r"tw_shop", r"\.worktrees", r"bnbbb222", r"bnaaa111", r"\bteam\b", r"\bsession\b", r"real change", r"merged change",
                     r"SECRET-7", r"TASK\.md", r"empty cart", r"index [0-9a-f]{7}", self.target[:7], self.base[:7]):
            self.assertIsNone(re.search(word, text, re.I), word)

    @staticmethod
    def read_names(out):
        return sorted(os.listdir(out))

    def test_a_generated_file_is_named_but_not_shown(self):
        out, key = self.pack()
        (real,) = [i for i, v in key["diffs"].items() if v["source"] == "real change"]
        self.assertIn("package-lock.json", self.diffs(out)[real])
        self.assertNotIn('"lock"', self.diffs(out)[real])

    def test_the_order_and_the_names_change_with_the_seed_and_repeat_with_it(self):
        orders = set()
        for seed in range(8):
            out, key = self.pack(seed)
            orders.add(tuple(key["diffs"][i]["source"] for i in sorted(key["diffs"])))
        self.assertGreater(len(orders), 2)
        again = self.pack(3)[1]
        self.assertEqual(again, self.pack(3)[1])

    def test_refuses_two_runs_of_one_setup_another_task_an_empty_result_and_a_key_beside_the_diffs(self):
        own = tempfile.TemporaryDirectory()  # this test changes the runs
        self.addCleanup(own.cleanup)
        self.build(os.path.realpath(own.name))
        with self.assertRaisesRegex(SystemExit, "one run of each setup"):
            self.pack(runs=[self.session, self.session])
        g.git(os.path.join(self.team, "clone"), "checkout", "-q", "-f", "-B", "bench", self.base)
        with self.assertRaisesRegex(SystemExit, "no change"):
            self.pack()
        with open(os.path.join(self.session, "run.json")) as f:
            info = dict(json.load(f), target=self.base)
        with open(os.path.join(self.session, "run.json"), "w") as f:
            json.dump(info, f)
        with self.assertRaisesRegex(SystemExit, "another task"):
            self.pack()
        with self.assertRaisesRegex(SystemExit, "key"):
            pack.pack(self.task, "b", [self.session, self.team], os.path.join(self.root, "o"), os.path.join(self.root, "o", "key.json"))


    def test_a_run_that_does_not_count_is_refused_and_the_reason_is_named(self):
        for setup, change, reason in g.UNCOUNTED:
            run = getattr(self, setup)
            g.ended(run, setup, self.target, **change)
            with self.assertRaises(SystemExit, msg=reason) as e:
                self.pack()
            self.assertIn(reason, str(e.exception))
            self.assertIn(os.path.basename(run), str(e.exception))
            g.ended(run, setup, self.target)

    def test_a_run_that_a_limit_stopped_is_packed_and_only_the_caller_is_told(self):
        # The limit came before the review. The run still counts.
        g.ended(self.session, "session", self.target, end="limit", ended="spending limit reached: $45.10 of $45.00", reviewed=False)
        self.addCleanup(g.ended, self.session, "session", self.target)
        printed = io.StringIO()
        with contextlib.redirect_stdout(printed):
            out, _ = self.pack()
        self.assertIn("did not finish: spending limit reached", printed.getvalue())
        self.assertIn("bnaaa111", printed.getvalue())
        text = "".join(self.diffs(out).values())
        self.assertNotRegex(text, r"(?i)did not finish|spending limit")


    def test_a_run_whose_leak_hits_are_all_overruled_is_packed_and_only_the_caller_is_told(self):
        self.addCleanup(g.ended, self.team, "team", self.target)
        ruling = "aaaa1111 yes: the run wrote it in two parts\n\nbbbb2222 yes: it is a step of the brief"
        g.ended(self.team, "team", self.target, leaks=g.HITS, leaks_ruling=ruling, end="limit", ended="time limit reached")
        with contextlib.redirect_stdout(io.StringIO()) as printed:
            out, _ = self.pack()
        for note in ("did not finish: time limit reached", "leak hit overruled: line total = add_up(cart) (ruling: the run wrote it in two parts)",
                     "leak hit overruled: pull-request PR 41 (ruling: it is a step of the brief)"):
            self.assertIn("team, %s: %s\n" % (self.team, note), printed.getvalue())
        text = "".join(open(os.path.join(out, n)).read() for n in self.read_names(out))
        self.assertNotRegex(text, r"(?i)overruled|two parts|add_up")

    def call(self, *flags):
        """(exit code, key) of one call at the command line."""
        out, key, brief = [os.path.join(self.out, n) for n in ("alone", "alone.json", "brief.md")]
        with open(brief, "w") as f:
            f.write("Add up the cart.\n")
        with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()) as err:
            try:
                code = pack.main(["--task-file", os.path.join(self.root, "task.json"), "--brief", brief, "--out", out, "--key-out", key] + list(flags))
            except SystemExit as e:
                return e.code, err.getvalue()
        with open(key) as f:
            return code, json.load(f)

    def test_a_task_without_runs_gets_a_key_that_holds_the_real_change_alone(self):
        code, key = self.call()
        self.assertEqual(code, 0, key)
        self.assertEqual(list(key["diffs"].values()), [{"source": "real change", "run_dir": None}])
        self.assertEqual(key["known_defect"], "wrong for an empty cart")

    def test_one_run_alone_is_refused_at_the_command_line(self):
        code, err = self.call("--run", self.session)
        self.assertEqual(code, 2)
        self.assertIn("one session run and one team run", err)

    def test_a_silent_run_counts_after_a_ruling_with_a_reason(self):
        self.addCleanup(g.ended, self.session, "session", self.target)
        g.ended(self.session, "session", self.target, ruling="yes", **g.SILENT)
        with self.assertRaisesRegex(SystemExit, "yes: <reason>"):
            self.pack()
        g.ended(self.session, "session", self.target, ruling="yes: no error, it waited for an answer", **g.SILENT)
        with contextlib.redirect_stdout(io.StringIO()) as printed:
            self.pack()
        self.assertIn("did not finish: session builder went silent", printed.getvalue())
        self.assertIn("it waited for an answer", printed.getvalue())
        g.ended(self.session, "session", self.target, ruling="yes: one error early on, and it worked for hours after it", **g.LIMITED)
        with contextlib.redirect_stdout(io.StringIO()) as printed:
            self.pack()
        self.assertIn("did not finish: time limit reached (ruling: one error early on", printed.getvalue())


if __name__ == "__main__":
    unittest.main()
