"""Shared code for the gains-study tools: read Claude Code transcripts and price tokens.

Never writes outside the paths a caller gives it. Reads transcripts only.
"""
import json
import os
import re

HERE = os.path.dirname(os.path.abspath(__file__))
PRICES_PATH = os.path.join(HERE, "prices.json")
# The tool-visible token types, in the order the CSV and reports print them.
TYPES = ("input", "output", "cache_read", "cache_write_5m", "cache_write_1h", "cache_creation_unsplit")


# Files that a program writes. Two changes that install the same package hold the same lines in them.
GENERATED = re.compile(r"(^|/)(package-lock\.json|npm-shrinkwrap\.json|pnpm-lock\.yaml|go\.sum|[^/]*\.(lock|lockb|snap|min\.js|map))$")
# Models with a second, higher price for a request whose whole prompt is over this many tokens.
LONG_PROMPT = {"claude-haiku-5-5": 100_000, "openai/gpt-6.3-astra": 272_000}


class PriceError(Exception):
    pass


def load_prices(path=PRICES_PATH):
    with open(path) as f:
        return json.load(f)


def base_model(prices, model):
    """Resolve a model id to a price-table id, or raise PriceError naming the id."""
    model = prices.get("aliases", {}).get(model, model)
    if model not in prices["models"]:
        raise PriceError("no price for model id %r (add it to prices.json)" % model)
    return model


def usd(prices, model, tokens):
    """Price one {type: count} dict for one model, in USD."""
    p = prices["models"][base_model(prices, model)]
    rate = {"input": p["input"], "output": p["output"], "cache_read": p["cache_read"],
            "cache_write_5m": p["cache_write_5m"], "cache_write_1h": p["cache_write_1h"],
            "cache_creation_unsplit": p["cache_write_1h"]}
    return sum(tokens.get(t, 0) * rate[t] for t in TYPES) / 1e6


def _split(usage, model):
    """One usage dict -> {type: count}. An unsplit cache write is counted apart, priced at 1h."""
    out = dict.fromkeys(TYPES, 0)
    out["input"] = usage.get("input_tokens") or 0
    out["output"] = usage.get("output_tokens") or 0
    out["cache_read"] = usage.get("cache_read_input_tokens") or 0
    total = usage.get("cache_creation_input_tokens") or 0
    cc = usage.get("cache_creation")
    if isinstance(cc, dict) and (cc.get("ephemeral_5m_input_tokens") is not None
                                 or cc.get("ephemeral_1h_input_tokens") is not None):
        out["cache_write_5m"] = cc.get("ephemeral_5m_input_tokens") or 0
        out["cache_write_1h"] = cc.get("ephemeral_1h_input_tokens") or 0
        out["cache_creation_unsplit"] = max(total - out["cache_write_5m"] - out["cache_write_1h"], 0)
    else:
        out["cache_creation_unsplit"] = total
    return out


def priced_as(model, tokens):
    """The price-table id for one request: the model, or its long-prompt entry."""
    prompt = sum(v for k, v in tokens.items() if k != "output")
    return model + ":long" if prompt > LONG_PROMPT.get(model, float("inf")) else model


def assistant_records(path):
    """Yield (key, model, timestamp, {model: tokens}, cwd) per assistant line with billable usage.

    key is message.id, else requestId, else file:line (never deduped).
    Messages from <synthetic> carry no billable usage and are skipped.
    shortcut: an `iterations` entry whose type is not "message" (an advisor call) is priced under
    its own model; none exist in the transcripts seen so far, so that path is untested on real data.
    """
    with open(path, errors="replace") as f:
        for n, line in enumerate(f):
            if '"assistant"' not in line:
                continue
            try:
                o = json.loads(line)
            except ValueError:
                continue
            m = o.get("message")
            if o.get("type") != "assistant" or not isinstance(m, dict):
                continue
            model, usage = m.get("model"), m.get("usage")
            if not isinstance(usage, dict) or model == "<synthetic>":
                continue
            if not model:
                raise PriceError("%s line %d: usage without a model id" % (path, n + 1))
            key = m.get("id") or o.get("requestId") or "%s:%d" % (path, n)
            tokens = _split(usage, model)
            by_model = {priced_as(model, tokens): tokens}
            for it in usage.get("iterations") or []:
                if it.get("type", "message") != "message":
                    im = it.get("model")
                    if not im:
                        raise PriceError("%s line %d: iteration without a model id" % (path, n + 1))
                    t = by_model.setdefault(im, dict.fromkeys(TYPES, 0))
                    for k, v in _split(it, im).items():
                        t[k] += v
            yield key, model, o.get("timestamp"), by_model, o.get("cwd")


def transcript_cwd(path):
    """The first `cwd` a transcript's lines carry, or None."""
    with open(path, errors="replace") as f:
        for line in f:
            if '"cwd"' in line:
                try:
                    c = json.loads(line).get("cwd")
                except ValueError:
                    continue
                if c:
                    return c
    return None


def transcript_first_ts(path):
    """The first `timestamp` a transcript's lines carry, or None."""
    with open(path, errors="replace") as f:
        for line in f:
            if '"timestamp"' in line:
                try:
                    t = json.loads(line).get("timestamp")
                except ValueError:
                    continue
                if t:
                    return t
    return None


def add(into, more):
    for k, v in more.items():
        into[k] = into.get(k, 0) + v


def collect(paths, start=None, end=None):
    """Sum tokens over transcript files, counting each message id once across all of them.

    The last line of an id wins: a streamed response ends with its final count, and subagent files
    carry a placeholder `output_tokens` on the early lines of a message. The message is attributed
    to the first file that carries it.
    Returns {path: {model: {type: n}}}.
    start and end are ISO timestamps (inclusive); a message outside them is not counted,
    and a message without a timestamp is not counted when either bound is set.
    """
    final = {}  # key -> [first path, timestamp, by_model]
    for p in paths:
        for key, _model, ts, by_model, _cwd in assistant_records(p):
            if key in final:
                final[key][1:] = [ts, by_model]
            else:
                final[key] = [p, ts, by_model]
    result = {p: {} for p in paths}
    for p, ts, by_model in final.values():
        if (start or end) and (not ts or (start and ts < start) or (end and ts > end)):
            continue
        for m, toks in by_model.items():
            add(result[p].setdefault(m, {}), toks)
    return result


def merge_models(per_file):
    """{path: {model: tokens}} -> {model: tokens}."""
    out = {}
    for per in per_file.values():
        for m, toks in per.items():
            add(out.setdefault(m, {}), toks)
    return out


def total_usd(prices, by_model):
    return sum(usd(prices, m, t) for m, t in by_model.items())


def git(repo, *args, check=True, env=None):
    """Run git in `repo` with an argument list (never a shell); return stdout text."""
    import subprocess
    r = subprocess.run(["git", "-C", repo] + list(args), stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                       universal_newlines=True, env=env)
    if check and r.returncode != 0:
        raise RuntimeError("git %s failed in %s: %s" % (" ".join(args), repo, r.stderr.strip()))
    return r.stdout


# Files a task must never touch (AGENTS.md "protected files").
PROTECTED_FILES = {"Cargo.toml", "Cargo.lock", "clippy.toml", "rustfmt.toml", "rust-toolchain.toml", ".cargo/config.toml"}
PROTECTED_DIRS = ("scripts/", "xtask/", "tests/fakes/", "docs/adr/")


def is_protected(path):
    return path in PROTECTED_FILES or path.startswith(PROTECTED_DIRS)


def is_test_only(path):
    """A file that holds tests and nothing else: crates/<crate>/tests/**, ui/**/*.test.ts(x)."""
    return bool(re.match(r"crates/[^/]+/tests/.+", path) or re.match(r"ui/.+\.test\.tsx?$", path))
