import json
import os
import subprocess
import tempfile
import unittest
from unittest import mock

import grader
import walls


class Box(unittest.TestCase):
    """What the walls hand to every session of a run. The sandbox itself is tested by walltest.py."""

    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.run_dir = os.path.realpath(d.name)
        self.clone = os.path.join(self.run_dir, "clone")
        os.makedirs(self.clone)

    def settings(self, mcp=None):
        if mcp is not None:
            with open(os.path.join(self.clone, ".mcp.json"), "w") as f:
                f.write(mcp)
        with open(os.path.join(walls.make_box(self.run_dir), "claude", "settings.json")) as f:
            return json.load(f)

    def test_every_subagent_is_forced_onto_the_one_model(self):
        env = walls.environment(self.run_dir, 1)
        self.assertEqual((env["CLAUDE_CODE_SUBAGENT_MODEL"], env.get("CLAUDE_CODE_SUBAGENT_MODEL_FORCE")), (walls.MODEL, "1"))

    def test_the_servers_of_the_repositorys_own_mcp_file_are_switched_off(self):
        got = self.settings(json.dumps({"mcpServers": {"shop-search": {"command": "x"}, "docs": {"url": "y"}}}))
        self.assertEqual(got["disabledMcpjsonServers"], ["docs", "shop-search"])

    def test_a_repository_without_a_usable_mcp_file_is_no_error(self):
        for text in (None, "not json", "[]", "{}"):
            self.setUp()
            self.assertEqual(self.settings(text)["disabledMcpjsonServers"], [])

    def test_the_end_of_a_turn_is_marked_for_the_session_that_ended_it(self):
        command = self.settings()["hooks"]["Stop"][0]["hooks"][0]["command"]
        sid = "0f3c9a2e-5b1d-4c7e-8f2a-6d4b3c2a1e0f"
        # The last message of a session can hold the same words.
        said = json.dumps({"session_id": sid, "last_assistant_message": 'It printed {"session_id":"11111111"} twice.'})
        subprocess.run(command, shell=True, input=said, universal_newlines=True, check=True)
        self.assertEqual(os.listdir(os.path.join(self.run_dir, "box", "ctl", "turns")), [sid])
        self.assertTrue(os.path.exists(walls.turn_marker(os.path.join(self.run_dir, "box"), sid)))


class Opened(unittest.TestCase):
    """What a caller opens for one program, in the real sandbox and with an invented home folder."""

    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.d = os.path.realpath(d.name)
        self.home = os.path.join(self.d, "home")
        self.run_dir = os.path.join(self.d, "bnaaa111")
        os.makedirs(os.path.join(self.run_dir, "clone"))
        for name in (".pi/agent/auth.json", ".pi/agent/mcp-auth.json", ".pi/agent/sessions/other.jsonl", ".pi/agent/cc-cli-logs/a.log",
                     ".pi/agent/install/releases/1.0.0/pi.js", ".pi/agent/install/releases/0.9.0/pi.js", ".pi/agent/install/current-version", "Library/Keychains/login.db"):
            path = os.path.join(self.home, name)
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, "w") as f:
                f.write("1.0.0\n")

    def readable(self, **opened):
        """The files of the invented home that a command inside the walls can read."""
        with mock.patch.dict(os.environ, HOME=self.home), walls.Walls(self.run_dir, **opened) as w:
            paths = [os.path.join(folder, n) for folder, _, names in os.walk(self.home) for n in names]
            script = 'for p; do /bin/cat "$p" >/dev/null 2>&1 && echo "$p"; done; true'
            out = w.run(["/bin/sh", "-c", script, "sh"] + paths, stdout=subprocess.PIPE, universal_newlines=True).stdout
            return sorted(os.path.relpath(p, self.home) for p in out.splitlines())

    def test_an_opened_folder_opens_nothing_beside_it(self):
        self.assertEqual(self.readable(), ["Library/Keychains/login.db"])
        self.assertEqual(self.readable(read=[self.home + "/.pi/agent/install/releases/1.0.0"], closed=[self.home + "/Library/Keychains"]),
                         [".pi/agent/install/releases/1.0.0/pi.js"])

    def test_the_pi_grader_reads_its_own_program_and_no_login(self):
        with mock.patch.dict(os.environ, HOME=self.home):
            opened = grader.Pi.opening(self.run_dir, "k")
        self.assertEqual(self.readable(**opened), [".pi/agent/install/releases/1.0.0/pi.js"])

    def test_a_host_and_a_variable_reach_only_the_run_that_got_them(self):
        with walls.Walls(self.run_dir, hosts=["openrouter.ai"], env={"SOME_KEY": "k"}) as w:
            self.assertIn("openrouter.ai", w.proxy.hosts)
            self.assertEqual(w.run(["/bin/sh", "-c", "echo $SOME_KEY"], stdout=subprocess.PIPE).stdout, b"k\n")
        with walls.Walls(self.run_dir) as w:
            self.assertNotIn("openrouter.ai", w.proxy.hosts)
            self.assertEqual(w.run(["/bin/sh", "-c", "echo $SOME_KEY"], stdout=subprocess.PIPE).stdout, b"\n")


if __name__ == "__main__":
    unittest.main()
