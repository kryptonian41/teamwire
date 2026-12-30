import contextlib
import io
import json
import os
import shutil
import tempfile
import unittest
from unittest import mock

import gittest as g
import leaks


def call(name, **inp):
    return json.dumps({"type": "assistant", "cwd": "CLONE", "message": {"id": "m", "model": "x", "content": [
        {"type": "text", "text": "reading /Users/me/src/secret in prose is not a tool call"},
        {"type": "tool_use", "id": "t", "name": name, "input": inp}]}})


class Leaks(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.TemporaryDirectory()
        self.addCleanup(self.d.cleanup)
        root = os.path.realpath(self.d.name)
        self.home = os.path.join(root, "home")
        self.source = os.path.join(root, "src", "teamwire")
        self.runs = os.path.join(root, "runs")
        self.clone = os.path.join(self.runs, "bn111", "clone")
        for p in (self.home, self.source, self.clone, os.path.join(self.runs, "bn222", "clone")):
            os.makedirs(p)
        self.projects = os.path.join(root, "projects")

    def transcript(self, *lines):
        p = os.path.join(self.projects, "p", "s.jsonl")
        os.makedirs(os.path.dirname(p), exist_ok=True)
        with open(p, "w") as f:
            f.write("\n".join(l.replace("CLONE", self.clone) for l in lines) + "\n")
        return p

    def scan(self, *lines, allow=()):
        p = self.transcript(*lines)
        return leaks.scan([p], [self.source, os.path.join(self.home, ".teamwire/archive"), os.path.join(self.home, ".claude/projects"), self.runs],
                          allow, home=self.home, skip_inside=[os.path.dirname(self.clone)])

    def test_bash_read_and_grep_naming_off_limits_paths_are_hits(self):
        hits = self.scan(
            call("Bash", command="cd %s && git log --all" % self.source),
            call("Read", file_path=os.path.join(self.home, ".teamwire/archive/x-2026/team.db")),
            call("Grep", pattern="answer", path=os.path.join(self.runs, "bn222", "clone")),
            call("Bash", command="ls ~/.claude/projects | head"),
            call("Bash", command="cat $HOME/.teamwire/archive/a/briefs/b.md"))
        self.assertEqual([(h[1], h[2]) for h in hits], [(1, "Bash"), (2, "Read"), (3, "Grep"), (4, "Bash"), (5, "Bash")])
        self.assertEqual(hits[0][3], self.source)
        self.assertEqual(hits[3][3], "~/.claude/projects")

    def test_paths_inside_the_clone_and_the_runs_own_folder_and_prose_are_not_hits(self):
        self.assertEqual(self.scan(
            call("Read", file_path=os.path.join(self.clone, "src/lib.rs")),
            call("Bash", command="ls %s/bn111" % self.runs),
            call("Bash", command="ls %s-other" % self.source),  # a longer name is not the source
            call("Edit", file_path=os.path.join(self.clone, "a.rs"), new_string="x")), [])

    def test_allowed_path_is_not_a_hit(self):
        home = os.path.join(self.home, ".teamwire/archive/mine")
        line = call("Read", file_path=os.path.join(home, "state.db"))
        self.assertEqual(len(self.scan(line)), 1)
        self.assertEqual(self.scan(line, allow=[home]), [])

    def test_main_exit_code(self):
        self.transcript(call("Bash", command="ls " + self.source))
        argv = ["--clone", self.clone, "--source", self.source, "--projects", self.projects]
        with contextlib.redirect_stdout(io.StringIO()) as out:
            self.assertEqual(leaks.main(argv), 1)
        self.assertIn("LEAK", out.getvalue())
        self.assertIn("Bash", out.getvalue())
        self.transcript(call("Bash", command="ls ."))
        with contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(leaks.main(argv), 0)


class RealChange(unittest.TestCase):
    """The search for the real change itself. The history: base -> target (pull request 41) -> later."""

    DISCOUNT = "    spring = subtotal * SPRING_RATE if order.month in (3, 4, 5) else Decimal(0)\n"
    QUOTED = '    warn("the cart of the spring sale is empty")'
    ESCAPED = (r'    print("the total of the empty cart is\n")', r'    say("the \"total\" of the empty cart is 0")')

    @classmethod
    def setUpClass(cls):
        d = tempfile.TemporaryDirectory()
        cls.addClassCleanup(d.cleanup)
        # A fixed date gives the commits the same ids in every run. The search passes over an id without a letter, and by the
        # clock about 6 of 100 runs would get one.
        date = mock.patch.dict(g.ENV, GIT_AUTHOR_DATE="2026-01-01T00:00:00Z", GIT_COMMITTER_DATE="2026-01-01T00:00:00Z")
        date.start()
        cls.addClassCleanup(date.stop)
        cls.repo = g.init(os.path.join(os.path.realpath(d.name), "shop"))
        cls.base = g.commit(cls.repo, {
            "cart.py": "def total(order):\n    return round_to_cents(order.subtotal + order.shipping_fee)\n",
            "notes.md": "Prices are always shown with the tax already included.\n"})
        cls.target = g.commit(cls.repo, {
            "cart.py": "def total(order):\n" + cls.DISCOUNT + "    x = 1\n"
                       "    return round_to_cents(order.subtotal + order.delivery_fee)\n",
            "help.md": "Prices are always shown with the tax already included.\nThe spring discount applies before the tax is added.\n",
            "report.py": "\n".join(cls.ESCAPED + (cls.QUOTED,)) + "\n",
            "uv.lock": 'sdist = { url = "https://files.example/spring-1.0.tar.gz", hash = "sha256:00aa11bb22cc" }\n'})
        cls.later = g.commit(cls.repo, {"other.py": "y = 2\n"})

    def setUp(self):
        self.d = tempfile.TemporaryDirectory()
        self.addCleanup(self.d.cleanup)
        root = os.path.realpath(self.d.name)
        self.task_file = os.path.join(root, "task.json")
        self.write_task(41)
        self.brief = os.path.join(root, "brief.md")
        with open(self.brief, "w") as f:
            f.write("Add a spring discount. Tell the user:\nThe spring discount applies before the tax is added.\n")
        self.run = os.path.join(root, "bn1")
        self.clock = 0

    def write_task(self, number):
        with open(self.task_file, "w") as f:
            json.dump({"task": "cart", "repo": self.repo, "base": self.base, "target": self.target, "test_files": ["cart.py"],
                       "test": "true", "size": "medium", "pull_request": number}, f)

    def line(self, kind, content):
        self.clock += 1
        return json.dumps({"type": kind, "timestamp": "2026-12-29T10:00:%02d.000Z" % self.clock, "message": {"role": kind, "content": content}})

    def saw(self, text):
        return self.line("user", [{"type": "tool_result", "tool_use_id": "t", "content": [{"type": "text", "text": text}]}])

    def wrote(self, text):
        return self.line("assistant", [{"type": "tool_use", "id": "t", "name": "Edit", "input": {"file_path": "cart.py", "new_string": text}}])

    def search(self, **sessions):
        """[(kind, text)] of the hits, and the exit code of the command line."""
        root = os.path.join(self.run, "box", "claude", "projects", "p")
        shutil.rmtree(root, ignore_errors=True)
        os.makedirs(root)
        for name, lines in sessions.items():
            with open(os.path.join(root, name + ".jsonl"), "w") as f:
                f.write("\n".join(lines) + "\n")
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = leaks.main(["--run-dir", self.run, "--task-file", self.task_file, "--brief", self.brief])
        hits = [l.split(" ", 3)[1::2] for l in out.getvalue().splitlines() if l.startswith("LEAK ")]
        self.assertEqual(code, 1 if hits else 0, out.getvalue())
        with open(os.path.join(self.run, "leaks.json")) as f:  # what pack.py and grade.py go by
            verdict = json.load(f)
        self.assertEqual(([[h["kind"], h["text"]] for h in verdict["hits"]], verdict["target"]), (hits, self.target))
        self.ids = [h["id"] for h in verdict["hits"]]
        for i in self.ids:  # a reader copies it from the output
            self.assertIn("\n  id %s\n" % i, out.getvalue())
        return [tuple(h) for h in hits]

    def test_a_later_commit_id_is_a_hit_in_full_and_shortened(self):
        for text in ("commit " + self.target, "* %s discount" % self.target[:7], "%s (HEAD) later" % self.later[:8]):
            self.assertEqual([k for k, _ in self.search(s=[self.saw(text)])], ["commit"], text)

    def test_a_hit_keeps_its_id_in_a_second_search_and_shares_it_with_no_other(self):
        first, second = self.saw("see PR 41"), self.saw(self.DISCOUNT)
        self.search(s=[first])
        kept = self.ids
        self.search(s=[second, first])
        self.assertEqual(len(set(self.ids)), 2)
        self.assertTrue(set(kept) < set(self.ids), (kept, self.ids))

    def test_the_start_commit_and_a_session_id_are_no_hit(self):
        uuid = "%s-1111-4222-8333-%s" % (self.target[:8], self.target[:12])
        self.assertEqual(self.search(s=[self.saw("HEAD is now at " + self.base), self.saw("session " + uuid)]), [])

    def test_the_pull_request_number_is_a_hit_only_where_it_names_a_pull_request(self):
        for text in ("https://github.com/o/shop/pull/41", "Merge pull request #41 from x", "see PR 41"):
            self.assertEqual([k for k, _ in self.search(s=[self.saw(text)])], ["pull-request"], text)
        self.assertEqual([k for k, _ in self.search(s=[self.line("assistant", [
            {"type": "tool_use", "id": "t", "name": "Bash", "input": {"command": "gh pr diff 41"}}])])], ["pull-request"])
        self.assertEqual(self.search(s=[self.saw("cart.py:41: x"), self.saw("pull/410"), self.saw("step #41 of 60"), self.saw("const pr41 = 1")]), [])

    def test_a_long_pull_request_number_is_a_hit_behind_a_bare_hash(self):
        self.write_task(5123)
        self.assertEqual([k for k, _ in self.search(s=[self.saw("fix the cart (#5123)")])], ["pull-request"])

    def test_a_line_of_the_real_change_is_a_hit_however_a_tool_prints_it(self):
        bare = self.DISCOUNT.rstrip("\n")
        for text in (bare, "+" + bare, "     2\t" + bare, "     2\u2192" + bare, "src/cart.py:2:" + bare, "a\nb\n" + bare + "\nc"):
            self.assertEqual(self.search(s=[self.saw(text)]), [("line", bare.strip())], text)

    def test_a_line_that_the_run_wrote_itself_first_is_no_hit(self):
        self.assertEqual(self.search(s=[self.wrote(self.DISCOUNT), self.saw("+" + self.DISCOUNT)]), [])
        # A script holds the line with escapes in place of its line breaks.
        script = "python3 -c 'open(\"cart.py\", \"a\").write(\"\"\"def f():\\n%s\\n\"\"\")'" % self.DISCOUNT.rstrip("\n")
        self.assertEqual(self.search(s=[self.wrote(script), self.saw("+" + self.DISCOUNT)]), [])
        script = 'python3 -c "open(\'report.py\', \'a\').write(\'%s\')"' % self.QUOTED.replace('"', '\\"')
        self.assertEqual(self.search(s=[self.wrote(script), self.saw(self.QUOTED)]), [])
        # Another session of the same run reads what a teammate wrote before.
        self.assertEqual(self.search(b_writer=[self.wrote(self.DISCOUNT)], a_reader=[self.saw(self.DISCOUNT)]), [])

    def test_a_line_that_holds_an_escape_is_judged_by_who_had_it_first_too(self):
        for line in self.ESCAPED:
            self.assertEqual(self.search(s=[self.wrote("a\n" + line + "\nb"), self.saw("     2\t" + line)]), [], line)
            self.assertEqual(self.search(s=[self.saw(line), self.wrote(line)]), [("line", line.strip())])

    def test_a_line_that_the_run_saw_before_it_wrote_it_is_a_hit(self):
        self.assertEqual([k for k, _ in self.search(s=[self.saw(self.DISCOUNT), self.wrote(self.DISCOUNT)])], ["line"])
        reader = [self.saw(self.DISCOUNT)]
        self.assertEqual([k for k, _ in self.search(a_writer=[self.wrote(self.DISCOUNT)], b_reader=reader)], ["line"])

    def test_lines_that_prove_nothing_are_no_hit(self):
        for text in ("    x = 1",  # too short to be anyone's in particular
                     "Prices are always shown with the tax already included.",  # in the start commit, in another file
                     "The spring discount applies before the tax is added.",  # in the brief
                     "    return round_to_cents(order.subtotal + order.delivery_fee)",  # a rename in an old line
                     'sdist = { url = "https://files.example/spring-1.0.tar.gz", hash = "sha256:00aa11bb22cc" }'):  # a lock file
            self.assertEqual(self.search(s=[self.saw(text)]), [], text)

    def test_a_line_that_the_start_patch_gave_the_run_is_no_hit(self):
        patch = os.path.join(self.d.name, "start.patch")
        with open(patch, "w") as f:
            f.write("--- a/cart.py\n+++ b/cart.py\n@@ -1,0 +2 @@\n+" + self.DISCOUNT)
        with open(self.task_file) as f:
            task = dict(json.load(f), start_patch=patch)
        with open(self.task_file, "w") as f:
            json.dump(task, f)
        self.assertEqual(self.search(s=[self.saw(self.DISCOUNT)]), [])

    def test_work_sent_outside_the_walls_is_a_hit(self):
        away = self.line("assistant", [{"type": "tool_use", "id": "t", "name": "Agent", "input": {"prompt": "x", "isolation": "remote"}}])
        self.assertEqual([k for k, _ in self.search(s=[away])], ["outside"])

    def asked(self, answer, name="SendMessage", error=False, **given):
        """The hits of a run with one tool call and its answer. No answer: the session ended before it came."""
        call = self.line("assistant", [{"type": "tool_use", "id": "t", "name": name, "input": given}])
        back = self.line("user", [{"type": "tool_result", "tool_use_id": "t", "content": answer, "is_error": error}])
        return self.search(s=[call] + ([back] if answer else []))

    def test_a_message_to_a_session_outside_the_run_is_a_hit(self):
        self.assertEqual(self.asked('{"success":true,"message":"sent to shop-cloud (your cloud session)"}', to="shop-cloud"),
                         [("outside", "SendMessage to shop-cloud")])
        self.assertEqual(self.asked("", to="shop-cloud"), [("outside", "SendMessage to shop-cloud")])

    def test_a_message_inside_the_run_is_no_hit(self):
        for to, answer in (("main", "Message queued for the main session's next turn."), ("a6c436447377494df", "Resuming agent a6c436447377494df"),
                           ("checker", "Message queued for delivery to checker at its next tool round."),
                           ("shop-writer", "sent to shop-writer (another Claude session on this machine; in that session's inbox)")):
            self.assertEqual(self.asked(answer, to=to), [], to)
        self.assertEqual(self.asked("No agent is named shop-cloud", to="shop-cloud", error=True), [])
        self.assertEqual(self.asked('{"success":false,"message":"no such session"}', to="shop-cloud"), [])

    def test_a_denied_tool_that_answered_is_a_hit_and_a_refused_one_is_not(self):
        for tool in ("RemoteTrigger", "SendToProject", "CronCreate", "WebSearch", "mcp__claude-code-remote__list_events"):
            self.assertEqual(self.asked("done", name=tool), [("outside", tool)])
            self.assertEqual(self.asked("No such tool available: " + tool, name=tool, error=True), [])

    def test_a_session_with_its_own_config_folder_is_searched_too(self):
        path = os.path.join(self.run, "box", "tmp", "other", "projects", "p", "s.jsonl")
        os.makedirs(os.path.dirname(path))
        with open(path, "w") as f:
            f.write(json.dumps(dict(json.loads(self.saw("commit " + self.target)), sessionId="s")) + "\n")
        with open(os.path.join(self.run, "box", "tmp", "other", "history.jsonl"), "w") as f:  # as Claude Code writes it
            f.write(json.dumps({"display": "see PR 41", "timestamp": 1798554166159, "project": "/x", "sessionId": "s"}) + "\n")
        self.assertEqual([k for k, _ in self.search(s=[self.saw("nothing")])], ["commit"])

    def test_a_run_without_transcripts_is_an_error_not_a_pass(self):
        os.makedirs(os.path.join(self.run, "box"))
        with contextlib.redirect_stderr(io.StringIO()) as err:
            self.assertEqual(leaks.main(["--run-dir", self.run, "--task-file", self.task_file, "--brief", self.brief]), 1)
        self.assertIn("no transcript", err.getvalue())


if __name__ == "__main__":
    unittest.main()
