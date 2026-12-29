import contextlib
import io
import json
import os
import shutil
import tempfile
import unittest

import clone
import gittest as g
import grade
import taskfile


class TaskFile(unittest.TestCase):
    """The history: base -> target (the real change) -> repair (fixes the known defect)."""

    @classmethod
    def setUpClass(cls):
        d = tempfile.TemporaryDirectory()
        cls.addClassCleanup(d.cleanup)
        cls.made = g.init(os.path.join(d.name, "shop"))
        cls.base = g.commit(cls.made, {"cart.py": "total = 0\n"})
        cls.target = g.commit(cls.made, {"cart.py": "total = 1\n", "tests/test_cart.py": "assert True\n"})
        cls.repair = g.commit(cls.made, {"cart.py": "total = 2\n"})

    def setUp(self):
        self.d = tempfile.TemporaryDirectory()
        self.addCleanup(self.d.cleanup)
        self.repo = shutil.copytree(self.made, os.path.join(self.d.name, "shop"))  # some tests add to it
        self.fields = {"task": "cart", "repo": self.repo, "base": self.base[:10], "target": self.target[:10],
                       "test_files": ["tests/test_cart.py"], "setup": None, "test": "pytest {files} --junitxml={junit}",
                       "size": "medium", "defect": "the total ignores the discount", "repair": self.repair[:10],
                       "pull_request": 41}

    def write(self, where=None, **changes):
        fields = {k: v for k, v in dict(self.fields, **changes).items() if v != "ABSENT"}
        path = os.path.join(where or self.d.name, "task.json")
        with open(path, "w") as f:
            json.dump(fields, f)
        return path

    def refusal(self, **changes):
        with self.assertRaises(taskfile.TaskError) as e:
            taskfile.load(self.write(**changes))
        return str(e.exception)

    def test_short_commits_become_full_ones_and_the_other_fields_are_kept(self):
        task = taskfile.load(self.write())
        self.assertEqual((task["base"], task["target"], task["repair"]), (self.base, self.target, self.repair))
        self.assertEqual((task["task"], task["size"], task["pull_request"]), ("cart", "medium", 41))
        self.assertEqual(task["repo"], os.path.realpath(self.repo))

    def test_optional_fields_get_a_default(self):
        task = taskfile.load(self.write(setup="ABSENT", defect="ABSENT", repair="ABSENT", pull_request="ABSENT"))
        self.assertEqual([task[k] for k in ("setup", "defect", "repair", "pull_request")], [None] * 4)
        self.assertEqual([task[k] for k in ("read", "local_ports", "hosts")], [[], [], []])

    def test_a_missing_unknown_or_wrong_field_is_named(self):
        self.assertIn("test_files", self.refusal(test_files="ABSENT"))
        self.assertIn("tset", self.refusal(tset="pytest"))
        self.assertIn("size", self.refusal(size="huge"))
        self.assertIn("test_files", self.refusal(test_files="tests/test_cart.py"))
        self.assertIn("test_files", self.refusal(test_files=[]))
        self.assertIn("defect", self.refusal(repair="ABSENT"))  # one half of the known defect

    def test_commits_must_exist_and_be_in_order(self):
        self.assertIn("target", self.refusal(target="0" * 40))
        self.assertIn("not an ancestor", self.refusal(base=self.target, target=self.base))
        # A repair in the start commit's history would mean the defect was gone before the change.
        self.assertIn("repair", self.refusal(repair=self.base))

    def test_a_test_file_must_exist_at_the_end_commit(self):
        self.assertIn("tests/test_gone.py", self.refusal(test_files=["tests/test_gone.py"]))

    def test_a_task_file_inside_this_repository_is_refused(self):
        with tempfile.TemporaryDirectory(dir=os.path.dirname(os.path.abspath(taskfile.__file__))) as inside:
            with self.assertRaises(taskfile.TaskError) as e:
                taskfile.load(self.write(where=inside))
        self.assertIn("outside", str(e.exception))

    # ---------- the two scripts that read it ----------

    # Stands in for a test runner: one JUnit case per file, which passes when cart.py holds total = 1 or more.
    RUNNER = ("ok=$(grep -c 'total = [1-9]' cart.py); { echo '<testsuites>'; for f in {files}; do "
              "if [ $ok = 1 ] && [ -f installed ]; then echo \"<testcase name='adds' file='$f'/>\"; "
              "else echo \"<testcase name='adds' file='$f'><failure/></testcase>\"; fi; done; echo '</testsuites>'; } > {junit}")

    def main(self, module, *args):
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            code = module.main(list(args))
        return code, out.getvalue() + err.getvalue()

    def make_run(self, path):
        root = os.path.join(self.d.name, "runs")
        code, text = self.main(clone, "--task-file", path, "--setup", "session", "--root", root)
        self.assertEqual(code, 0, text)
        (name,) = os.listdir(root)
        return os.path.join(root, name)

    def test_clone_ends_at_the_start_and_has_the_setup_done(self):
        run = self.make_run(self.write(setup="echo yes > installed"))
        with open(os.path.join(run, "run.json")) as f:
            info = json.load(f)
        self.assertEqual((info["task"], info["parent"], info["target"]), ("cart", self.base, self.target))
        self.assertEqual(g.git(info["clone"], "rev-list", "--all").split(), [self.base])
        self.assertTrue(os.path.exists(os.path.join(info["clone"], "installed")))

    def test_clone_fails_when_the_setup_fails_or_brings_in_a_later_commit(self):
        for setup, word in (("echo broken; exit 3", "exit 3"), ("git fetch -q %s develop" % self.repo, "leak-free")):
            root = os.path.join(self.d.name, "failed")
            code, text = self.main(clone, "--task-file", self.write(setup=setup), "--setup", "session", "--root", root)
            self.assertEqual(code, 1)
            self.assertIn(word, text)
            self.assertEqual(os.listdir(root), [])

    def test_grade_runs_the_tasks_own_commands(self):
        path = self.write(setup="touch installed", test=self.RUNNER)
        ref, out = os.path.join(self.d.name, "ref"), os.path.join(self.d.name, "out")
        code, text = self.main(grade, "reference", "--task-file", path, "--out", ref)
        self.assertEqual(code, 0, text)
        with open(os.path.join(ref, "expected.json")) as f:
            self.assertEqual(json.load(f)["expected"], ["tests/test_cart.py::adds"])
        run = self.make_run(path)
        g.ended(run, "session", self.target)
        args = ["score", "--task-file", path, "--run-dir", run, "--expected", os.path.join(ref, "expected.json"), "--out", out]
        for text, passed in (("total = 0\n", 0), ("total = 7\n", 1)):  # the start's code, then a correct result
            with open(os.path.join(run, "clone", "cart.py"), "w") as f:
                f.write(text)
            code, printed = self.main(grade, *args)
            self.assertEqual(code, 0, printed)
            with open(os.path.join(out, "score.json")) as f:
                score = json.load(f)
            self.assertEqual((score["hidden_passed"], score["hidden_total"], score["gate"]), (passed, 1, None))
        self.assertFalse(os.path.exists(os.path.join(run, "clone", "tests")))  # the hidden tests stay out of the run

    def test_score_refuses_a_run_that_does_not_count_and_names_the_reason(self):
        path = self.write(test="true")
        run, expected = self.make_run(path), os.path.join(self.d.name, "expected.json")
        with open(expected, "w") as f:
            json.dump({"commits": [], "base": self.base, "target": self.target, "expected": ["test command"]}, f)
        out = os.path.join(self.d.name, "out")
        args = ["score", "--task-file", path, "--run-dir", run, "--ref", "bench", "--expected", expected, "--out", out]
        for setup, change, reason in g.UNCOUNTED:
            g.ended(run, setup, self.target, **change)
            with self.assertRaises(SystemExit, msg=reason) as e:
                self.main(grade, *args)
            self.assertIn(reason, str(e.exception))
        g.ended(run, "session", self.target, end="limit", ended="time limit reached", reviewed=False)
        code, printed = self.main(grade, *args)
        self.assertEqual(code, 0)
        self.assertIn("did not finish: time limit reached", printed)
        g.ended(run, "session", self.target, leaks=g.HITS[:1], leaks_ruling="aaaa1111 yes: the run wrote it in two parts")
        code, printed = self.main(grade, *args)
        self.assertEqual(code, 0)
        self.assertIn("WARNING: leak hit overruled: line total = add_up(cart) (ruling: the run wrote it in two parts)", printed)

    def test_a_test_command_without_a_report_is_graded_by_its_exit_code(self):
        path = self.write(test="test -f {files} && grep -q 'total = 1' cart.py")
        ref = os.path.join(self.d.name, "ref")
        code, text = self.main(grade, "reference", "--task-file", path, "--out", ref)
        self.assertEqual(code, 0, text)
        with open(os.path.join(ref, "expected.json")) as f:
            self.assertEqual(json.load(f)["expected"], ["test command"])

    def test_a_reference_whose_tests_fail_is_refused(self):
        with self.assertRaises(SystemExit) as e:
            self.main(grade, "reference", "--task-file", self.write(test="false"), "--out", os.path.join(self.d.name, "ref"))
        self.assertIn("not usable", str(e.exception))

    def test_a_task_file_excludes_the_old_flags(self):
        for module, args in ((clone, ["--setup", "s", "--root", self.d.name]), (grade, ["reference", "--out", self.d.name])):
            with self.assertRaises(SystemExit), contextlib.redirect_stderr(io.StringIO()) as err:
                module.main(args + ["--task-file", self.write(), "--commit", self.target])
            self.assertIn("--task-file", err.getvalue())

    # ---------- a start patch and single tests ----------

    def patch(self, *changes):
        """A patch file against the start commit, made from (path, text) pairs."""
        work = os.path.join(self.d.name, "patching")
        g.git(self.d.name, "clone", "-q", self.repo, work)
        g.git(work, "checkout", "-q", self.base)
        for name, text in changes:
            with open(os.path.join(work, name), "w") as f:
                f.write(text)
        g.git(work, "add", "-A")
        path = os.path.join(self.d.name, "start.patch")
        with open(path, "w") as f:
            f.write(g.git(work, "diff", "--cached", "--binary") + "\n")
        return path

    def test_every_run_starts_from_the_same_patched_commit(self):
        path = self.write(start_patch=self.patch(("pin.txt", "six==1\n")), setup="test -f pin.txt")
        runs = os.path.join(self.d.name, "runs")
        infos = []
        for setup in ("session", "team"):
            code, text = self.main(clone, "--task-file", path, "--setup", setup, "--root", runs)
            self.assertEqual(code, 0, text)
        for name in os.listdir(runs):
            with open(os.path.join(runs, name, "run.json")) as f:
                infos.append(json.load(f))
            made = infos[-1]["clone"]
            self.assertEqual(g.git(made, "rev-list", "--all").split(), [infos[-1]["parent"], self.base])
            self.assertEqual(g.git(made, "status", "--porcelain"), "")
        self.assertEqual(infos[0]["parent"], infos[1]["parent"])
        self.assertEqual((infos[0]["base"], infos[0]["target"]), (self.base, self.target))

    def test_a_patch_that_does_not_apply_stops_the_clone(self):
        bad = os.path.join(self.d.name, "bad.patch")
        with open(bad, "w") as f:
            f.write("--- a/cart.py\n+++ b/cart.py\n@@ -1 +1 @@\n-total = 99\n+total = 98\n")
        code, text = self.main(clone, "--task-file", self.write(start_patch=bad), "--setup", "s", "--root", os.path.join(self.d.name, "runs"))
        self.assertEqual(code, 1)
        self.assertIn("start patch", text)

    def test_the_real_change_is_measured_from_the_patched_start(self):
        # The patch holds a part of the real change (tests/util.txt) and something the real change never had (pin.txt).
        g.git(self.repo, "checkout", "-q", "-b", "wide", self.base)
        wide = g.commit(self.repo, {"cart.py": "total = 1\n", "util.txt": "u\n", "tests/test_cart.py": "assert True\n"})
        task = taskfile.load(self.write(target=wide, repair="ABSENT", defect="ABSENT",
                                        start_patch=self.patch(("util.txt", "u\n"), ("pin.txt", "six==1\n"))))
        dest = os.path.join(self.d.name, "ends")
        start, end = taskfile.checkout_ends(task, dest)
        self.assertEqual(g.git(dest, "diff", "--name-only", start, end).split(), ["cart.py", "tests/test_cart.py"])
        self.assertTrue(os.path.exists(os.path.join(dest, "pin.txt")))  # the reference runs with the pin
        self.assertEqual(g.git(dest, "rev-parse", "HEAD"), end)

    def test_the_score_keeps_the_start_patch_in_the_test_files_that_it_puts_back(self):
        # The start has a test that contradicts the right fix. The patch corrects it, and the real change adds another test.
        old, new = "a\nassert total == 0\nb\nc\nd\n", "a\nassert total == 1\nb\nc\nd\n"
        g.git(self.repo, "checkout", "-q", "-b", "wrong-test", self.base)
        base = g.commit(self.repo, {"check.txt": old})
        target = g.commit(self.repo, {"check.txt": old + "real\n", "cart.py": "total = 1\n"})
        self.base = base  # patch() starts from it
        path = self.write(base=base, target=target, repair="ABSENT", defect="ABSENT", test_files=["check.txt"],
                          start_patch=self.patch(("check.txt", new)), test="grep -q real {files} && grep -q 'total == 1' {files}")
        ref, out = os.path.join(self.d.name, "ref"), os.path.join(self.d.name, "out")
        self.assertEqual(self.main(grade, "reference", "--task-file", path, "--out", ref)[0], 0)
        run = self.make_run(path)
        g.ended(run, "session", target)
        code, printed = self.main(grade, "score", "--task-file", path, "--run-dir", run, "--ref", "bench",
                                  "--expected", os.path.join(ref, "expected.json"), "--out", out)
        self.assertEqual(code, 0, printed)
        self.assertIn("hidden tests 1/1", printed)

    def test_a_start_patch_must_exist_outside_this_repository(self):
        self.assertIn("start_patch", self.refusal(start_patch="/nonexistent.patch"))
        self.assertIn("outside", self.refusal(start_patch=os.path.abspath(taskfile.__file__)))

    def test_only_the_listed_tests_run(self):
        # Stands in for a runner that takes single tests: one case per name it is given.
        command = ("{ echo '<testsuites>'; for t in {tests}; do echo \"<testcase name='$t' file='tests/test_cart.py'/>\"; done; "
                   "echo '</testsuites>'; } > {junit}")
        path = self.write(test=command, tests=["adds", "takes two items"])
        ref = os.path.join(self.d.name, "ref")
        code, text = self.main(grade, "reference", "--task-file", path, "--out", ref)
        self.assertEqual(code, 0, text)
        with open(os.path.join(ref, "expected.json")) as f:
            self.assertEqual(json.load(f)["expected"], ["tests/test_cart.py::adds", "tests/test_cart.py::takes two items"])

    def test_a_listed_test_that_does_not_run_makes_the_reference_unusable(self):
        path = self.write(test="echo \"<testsuites><testcase name='adds' file='a'/></testsuites>\" > {junit}; : {tests}", tests=["adds", "gone"])
        with self.assertRaises(SystemExit) as e:
            self.main(grade, "reference", "--task-file", path, "--out", os.path.join(self.d.name, "ref"))
        self.assertIn("2 tests are listed and 1 ran", str(e.exception))

    def test_a_list_of_tests_and_its_place_in_the_command_belong_together(self):
        self.assertIn("{tests}", self.refusal(tests=["adds"]))
        self.assertIn("tests", self.refusal(test="pytest {tests}"))


if __name__ == "__main__":
    unittest.main()
