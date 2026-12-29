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


if __name__ == "__main__":
    unittest.main()
