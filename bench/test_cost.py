import contextlib
import io
import json
import os
import tempfile
import unittest

import common
import cost


def msg(i, cwd, model="claude-opus-5-5", inp=1_000_000):
    return json.dumps({"type": "assistant", "cwd": cwd, "timestamp": "2026-10-22T10:00:00.000Z", "message": {
        "id": i, "model": model, "usage": {"input_tokens": inp, "output_tokens": 0}}})


class Cost(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.TemporaryDirectory()
        self.addCleanup(self.d.cleanup)
        root = os.path.realpath(self.d.name)
        self.clone = os.path.join(root, "real", "clone")
        os.makedirs(self.clone)
        self.link = os.path.join(root, "link")
        os.symlink(os.path.join(root, "real"), self.link)  # like /tmp -> /private/tmp
        self.projects = os.path.join(root, "projects")
        self.out = os.path.join(root, "out")

    def write(self, rel, *lines):
        p = os.path.join(self.projects, rel)
        os.makedirs(os.path.dirname(p), exist_ok=True)
        with open(p, "w") as f:
            f.write("\n".join(lines) + "\n")
        return p

    def run_cost(self, *extra, clone=None):
        err = io.StringIO()
        with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(err):
            code = cost.main(["--clone", clone or os.path.join(self.link, "clone"), "--projects", self.projects, "--out-dir", self.out] + list(extra))
        return code, err.getvalue()

    def result(self):
        with open(os.path.join(self.out, "cost-clone.json")) as f:
            return json.load(f)

    def test_finds_by_cwd_through_a_symlink_and_counts_each_message_once(self):
        wt = os.path.join(self.clone, ".worktrees", "member")
        self.write("p1/lead.jsonl", msg("m1", self.clone), msg("m1", self.clone), msg("m2", self.clone))
        self.write("p2/member.jsonl", msg("m3", wt, "claude-sonnet-5-5"))
        self.write("p3/other.jsonl", msg("x", "/somewhere/else"))
        self.write("p4/near.jsonl", msg("y", self.clone + "-sibling"))  # a name prefix is not "under"
        # a subagent beside the lead's session, repeating one parent message and adding one
        self.write("p1/lead/subagents/agent-1.jsonl", msg("m2", "/elsewhere"), msg("m4", "/elsewhere"))
        code, _ = self.run_cost()
        self.assertEqual(code, 0)
        r = self.result()
        self.assertEqual(len(r["files"]), 3)
        self.assertEqual(r["by_model"]["claude-opus-5-5"]["tokens"]["input"], 3_000_000)  # m1, m2, m4
        self.assertEqual(r["by_model"]["claude-sonnet-5-5"]["tokens"]["input"], 1_000_000)
        self.assertAlmostEqual(r["total_usd"], 3 * 4.0 + 2.0)
        self.assertAlmostEqual(sum(f["usd"] for f in r["files"]), r["total_usd"])

    def test_extra_session_id_and_its_subagents_are_included(self):
        self.write("p1/lead.jsonl", msg("m1", self.clone))
        self.write("cache/closer-sess.jsonl", msg("c1", "/cache/closer"))
        self.write("cache/closer-sess/subagents/agent-2.jsonl", msg("c2", "/cache/closer"))
        self.run_cost()
        self.assertAlmostEqual(self.result()["total_usd"], 4.0)
        self.run_cost("--session", "closer-sess")
        self.assertAlmostEqual(self.result()["total_usd"], 12.0)

    def test_claude_json_total_is_shown_beside_ours(self):
        self.write("p1/lead.jsonl", msg("m1", self.clone))
        j = os.path.join(self.d.name, "c.json")
        with open(j, "w") as f:
            json.dump({"type": "result", "total_cost_usd": 3.5}, f)
        self.run_cost("--claude-json", j)
        r = self.result()
        self.assertEqual((r["claude_total_cost_usd"], r["difference_usd"]), (3.5, 0.5))

    def test_a_transcript_from_an_earlier_run_at_the_same_path_is_left_out(self):
        def at(ts, i):
            return json.dumps({"type": "assistant", "cwd": self.clone, "timestamp": ts, "message": {
                "id": i, "model": "claude-opus-5-5", "usage": {"input_tokens": 1_000_000, "output_tokens": 0}}})
        self.write("p1/old.jsonl", at("2026-10-22T09:00:00.000Z", "old"))
        self.write("p1/new.jsonl", at("2026-10-22T11:00:00.000Z", "new"))
        self.write("p1/same-second.jsonl", at("2026-10-22T10:00:00.250Z", "edge"))
        self.write("p1/extra.jsonl", at("2026-10-22T08:00:00.000Z", "extra"))
        with open(os.path.join(os.path.dirname(self.clone), "run.json"), "w") as f:
            json.dump({"started_at": "2026-10-22T10:00:00Z"}, f)
        self.run_cost("--session", "extra")  # a session named by flag is always taken
        self.assertAlmostEqual(self.result()["total_usd"], 3 * 4.0)  # new, edge, extra

    def test_unknown_model_fails_and_names_the_id(self):
        self.write("p1/lead.jsonl", msg("m1", self.clone, "claude-mystery-9"))
        code, err = self.run_cost()
        self.assertEqual(code, 1)
        self.assertIn("claude-mystery-9", err)

    def test_no_transcript_is_an_error(self):
        os.makedirs(self.projects)
        self.assertEqual(self.run_cost()[0], 1)

    def test_the_worked_example_of_the_price_page(self):
        # https://platform.claude.com/docs/en/about-claude/pricing, read 2026-12-29: 10,000 uncached and 40,000
        # cached input tokens and 15,000 output tokens on Opus 5.6 cost $0.04 + $0.008 + $0.30.
        self.write("p1/lead.jsonl", json.dumps({"type": "assistant", "cwd": self.clone, "message": {
            "id": "m", "model": "claude-opus-5-6",
            "usage": {"input_tokens": 10_000, "cache_read_input_tokens": 40_000, "output_tokens": 15_000}}}))
        self.assertEqual(self.run_cost(), (0, ""))
        self.assertAlmostEqual(self.result()["total_usd"], 0.348)

    def test_haiku_costs_more_for_a_long_prompt_and_each_request_is_judged_alone(self):
        def haiku(i, inp, cached):
            return json.dumps({"type": "assistant", "cwd": self.clone, "message": {"id": i, "model": "claude-haiku-5-5", "usage": {
                "input_tokens": inp, "cache_read_input_tokens": cached, "output_tokens": 1_000_000}}})
        self.write("p1/lead.jsonl", haiku("short", 60_000, 40_000), haiku("long", 60_000, 40_001))
        self.run_cost()
        # short: 0.06*$0.10 + 0.04*$0.01 + $0.50; long: 0.06*$0.50 + 0.040001*$0.05 + $2.50
        self.assertAlmostEqual(self.result()["total_usd"], 0.5064 + 2.53200005)

    def test_a_run_folder_counts_every_session_in_its_box_whatever_its_cwd(self):
        run = os.path.join(os.path.realpath(self.d.name), "real")
        self.projects = os.path.join(run, "box", "claude", "projects")
        self.write("a/lead.jsonl", msg("m1", self.clone))
        self.write("b/closer.jsonl", msg("m2", "/cache/closer"))  # a closer works in a clone of its own
        self.write("a/lead/subagents/workflows/w1/agent-1.jsonl", msg("m3", self.clone))
        with contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(cost.main(["--run-dir", run, "--out-dir", self.out, "--name", "clone"]), 0)
        self.assertAlmostEqual(self.result()["total_usd"], 12.0)

    def test_a_run_folder_counts_a_session_with_its_own_config_folder_and_no_other_log(self):
        run = os.path.join(os.path.realpath(self.d.name), "real")
        self.projects = os.path.join(run, "box")
        own = json.dumps(dict(json.loads(msg("m2", self.clone)), sessionId="s"))
        self.write("claude/projects/a/lead.jsonl", msg("m1", self.clone))
        self.write("tmp/cfg/projects/a/nested.jsonl", json.dumps({"type": "summary", "sessionId": "s"}), own)
        self.write("tmp/copy.jsonl", own)  # one message in two files is paid once
        self.write("tmp/fixture.jsonl", msg("m3", self.clone, "claude-mystery-9"))
        self.write("tmp/broken.jsonl", "not json")
        self.write("tmp/checkout/old.jsonl", json.dumps(dict(json.loads(msg("m4", self.clone)), sessionId="s", timestamp="2026-10-01T10:00:00.000Z")))
        with open(os.path.join(run, "run.json"), "w") as f:
            json.dump({"started_at": "2026-10-22T10:00:00Z"}, f)
        with contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(cost.main(["--run-dir", run, "--out-dir", self.out, "--name", "clone"]), 0)
        self.assertAlmostEqual(self.result()["total_usd"], 8.0)

    def pi(self, provider, model, usd, i="r"):
        return json.dumps({"type": "message", "id": i, "message": {"role": "assistant", "provider": provider, "model": model, "usage": {
            "input": 1_000_000, "output": 100_000, "cacheRead": 0, "cacheWrite": 0, "cost": {"total": usd}}}})

    def price_pi(self, *lines):
        p = self.write("pi.jsonl", json.dumps({"type": "session", "cwd": "/x"}), *lines)
        err = io.StringIO()
        with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(err):
            code = cost.main(["--pi-session", p, "--out-dir", self.out, "--name", "clone"])
        return code, err.getvalue()

    def test_a_pi_session_costs_what_its_provider_charged(self):
        code, err = self.price_pi(self.pi("openrouter", "vendor/model-x", 0.25, "a"), self.pi("openrouter", "vendor/model-x", 0.5, "b"))
        self.assertEqual((code, err), (0, ""))
        self.assertAlmostEqual(self.result()["total_usd"], 0.75)

    def test_a_pi_message_without_a_charge_is_priced_from_the_table_or_stops(self):
        # pi records 0 for a Claude model on a subscription: 1M input at $4 and 0.1M output at $20.
        self.assertEqual(self.price_pi(self.pi("claude-bridge", "claude-opus-5-6", 0))[0], 0)
        self.assertAlmostEqual(self.result()["total_usd"], 6.0)
        code, err = self.price_pi(self.pi("openrouter", "vendor/model-x", 0))
        self.assertEqual(code, 1)
        self.assertIn("vendor/model-x", err)

    def listed(self, *lines):
        path = self.write("pi.jsonl", json.dumps({"type": "session", "cwd": "/x"}), *lines)
        return cost.price_pi([path], cost.common.load_prices(), at_list=True)["total_usd"]

    @staticmethod
    def used(tokens, kind="message", **more):
        """A line of a pi session: a message, or another entry that cost something."""
        usage = dict({"input": 0, "output": 0, "cacheRead": 0, "cacheWrite": 0}, cost={"total": 0.01}, **tokens)
        if kind == "message":
            return json.dumps({"type": kind, "message": {"role": "assistant", "model": "openai/gpt-6.3-astra", "usage": usage}})
        return json.dumps(dict({"type": kind, "usage": usage}, **more))

    def test_the_list_price_of_a_pi_session_leaves_out_what_the_provider_charged(self):
        # Per million tokens: input 8, output 40, cache read 0.4, cache write 10.
        self.assertAlmostEqual(self.listed(self.used({"input": 100_000, "output": 10_000, "cacheRead": 100_000, "cacheWrite": 10_000})), 0.8 + 0.4 + 0.04 + 0.1)

    def test_a_prompt_over_272000_tokens_costs_the_second_price_for_the_whole_request(self):
        self.assertAlmostEqual(self.listed(self.used({"input": 72_000, "cacheRead": 200_000, "output": 10_000})), 0.576 + 0.08 + 0.4)
        self.assertAlmostEqual(self.listed(self.used({"input": 72_001, "cacheRead": 200_000, "output": 10_000})), 72_001 * 16e-6 + 0.16 + 0.6)

    def test_what_pi_pays_for_beside_its_messages_counts_too(self):
        lines = [self.used({"input": 100_000}), self.used({"input": 100_000}, "compaction"),
                 self.used({"output": 10_000}, "usage", model="claude-opus-5-6")]
        self.assertAlmostEqual(self.listed(*lines), 0.8 + 0.8 + 0.2)

    def test_a_line_that_pi_is_still_writing_is_left_out(self):
        self.assertAlmostEqual(self.listed(self.used({"input": 100_000}), self.used({"input": 100_000})[:-9]), 0.8)


if __name__ == "__main__":
    unittest.main()
