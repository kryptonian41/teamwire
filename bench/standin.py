#!/usr/bin/env python3
"""Stands in for Claude Code in `runner.py --rehearse`, and for both graders in `grader.py --rehearse`: no model, no cost.

It takes a pasted message, writes a transcript with token counts, commits a line when it is asked to build
or fix, writes a report when it is asked to review, writes the last file, and runs the Stop hook. Asked to
prove a claim, it commits a proof and a fix; a claim that says "broken fix", "no proof" or "edits code" gets that.

With -p it is a grader: it reads the prompt from its input, saves a list of claims and ends. A brief that holds one
of the words in graded_session gets that ending instead.
"""
import json
import os
import re
import subprocess
import sys
import termios
import time
import tty


def read_message():
    """One submitted message: pasted blocks and keys, up to an Enter outside a paste."""
    data, pasting = b"", False
    while True:
        data += os.read(0, 65536)
        pasting = data.rfind(b"\x1b[200~") > data.rfind(b"\x1b[201~")
        if not pasting and data.endswith(b"\r"):
            return re.sub(rb"\x1b\[20[01]~", b"", data).decode("utf-8", "replace").replace("\r", "\n").strip()


def graded_session():
    """One print session of a grader, in the session format of Claude Code, or of pi when it gets a --session-dir."""
    pi = "--session-dir" in sys.argv
    arg = lambda name: sys.argv[sys.argv.index(name) + 1]
    text = sys.stdin.read()
    asked = lambda word: "rehearse " + word in text
    listed = re.search(r"\S+/claims\.json", text).group(0)
    path = (os.path.join(arg("--session-dir"), "stand-in_%s.jsonl" % arg("--session-id")) if pi else
            os.path.join(os.environ["CLAUDE_CONFIG_DIR"], "projects", "stand-in", arg("--session-id") + ".jsonl"))
    os.makedirs(os.path.dirname(path), exist_ok=True)
    model = "claude-opus-4-8" if asked("other model") else arg("--model").split("openrouter/")[-1]

    def answer(words, stop="end_turn", tokens=250_000, error=False):
        said = {"role": "assistant", "model": model, "content": [{"type": "text", "text": words}]}
        if pi:  # pi has words of its own for the end of a message, and keeps the text of an error apart
            failed = error or stop == "refusal"
            said.update(stopReason="error" if failed else {"end_turn": "stop", "tool_use": "toolUse"}[stop], errorMessage=words if failed else None,
                        content=[] if failed else said["content"],
                        usage={"input": tokens, "output": 0, "cacheRead": 0, "cacheWrite": 0, "cost": {"total": 0.01}})
            if asked("model named"):  # what the provider says answered, when it is not the name that pi asked for
                said["responseModel"] = re.search(r"rehearse model named (\S+),", text).group(1)
            line = {"type": "message", "message": said}
        else:
            said.update(id="m-%d" % time.time_ns(), stop_reason=stop, usage={"input_tokens": tokens, "output_tokens": 0})
            line = {"type": "assistant", "sessionId": arg("--session-id"), "isApiErrorMessage": error, "message": said}
        with open(path, "a") as f:
            f.write(json.dumps(dict(line, timestamp=time.strftime("%Y-%m-%dT%H:%M:%S.000Z", time.gmtime()))) + "\n")

    def save(claims):
        with open(listed, "w") as f:
            f.write(claims if isinstance(claims, str) else json.dumps(claims))

    claim = lambda n: {"diff": "x", "file": "cart.py", "line": n, "title": "defect %d" % n, "fails_when": "the cart is empty", "result": "it stops", "checked": "ran"}
    if asked("key"):  # a real session can run `env`, and what it prints is in its session file
        key = str(os.environ.get("OPENROUTER_API_KEY"))
        answer("I see the key %s." % key, "tool_use", 0)
        print("the key is", key, flush=True)
        with open("notes.txt", "w") as f:
            f.write(key + "\n")
        save([dict(claim(1), title="a key of %d letters" % len(key), result="it prints %s" % key)])
        if asked("key, then wait"):
            time.sleep(300)
    elif asked("many"):
        save([claim(n) for n in range(1, 10)])
    elif asked("some incomplete"):
        save([claim(1), dict(claim(2), result=" "), claim(3), "defect 4"] + [claim(n) for n in range(5, 10)])
    elif asked("none complete"):
        save([dict(claim(1), title=""), {"file": "cart.py"}])
    elif asked("empty"):
        save([])
    elif not asked("nothing saved"):
        save([claim(1)])
    if asked("foreign files"):  # what a test or a model that the session started leaves in the box
        box, claude = os.path.dirname(os.path.dirname(listed)), {"sessionId": "f", "type": "assistant"}
        said = lambda model: {"id": model, "model": model, "role": "assistant", "stop_reason": "refusal", "content": [], "usage": {"input_tokens": 9_000_000}}
        spent = {"role": "assistant", "model": "other/model-z", "stopReason": "error", "content": [], "usage": {"input": 9_000_000, "cost": {"total": 99}}}
        for name, line in (("tmp/fixture/a.jsonl", dict(claude, message=said("claude-test"))), ("claude/projects/other/b.jsonl", dict(claude, message=said("claude-haiku-5-5"))),
                           ("pi/sessions/--clone--/z_c.jsonl", {"type": "message", "message": spent})):
            os.makedirs(os.path.dirname(os.path.join(box, name)), exist_ok=True)
            with open(os.path.join(box, name), "w") as f:
                f.write(json.dumps(line) + "\n")
        time.sleep(5)  # the script looks at the price meanwhile
    if asked("broken list"):
        save('[{"diff": "x", ')
    if asked("wait"):  # it works on, and a program that it started has left its process group
        answer("I look further.", "tool_use", 25_000_000 if asked("wait and spend") else 0)
        started = subprocess.Popen(["/bin/sleep", "300"], start_new_session=True)
        with open(os.path.join(os.path.dirname(listed), "started.txt"), "w") as f:
            f.write(str(started.pid))
        time.sleep(300)
    if asked("half a line"):
        save([claim(1), claim(2)])
        time.sleep(4)
        save('[{"diff": "x", ')
        time.sleep(300)
    if asked("death"):
        answer("I look further.", "tool_use")
        sys.exit(3)
    if asked("refusal"):
        answer("I cannot help with that.", "refusal")
    elif asked("no login"):
        answer("Your login has expired" + (", key " + key if asked("key") else ""), "stop_sequence", 0, error=True)
        sys.exit(1)
    else:
        answer("I am done.")


def main():
    if "-p" in sys.argv:
        return graded_session()
    args = dict(zip(sys.argv[1::2], sys.argv[2::2]))
    path = os.path.join(os.environ["CLAUDE_CONFIG_DIR"], "projects", "stand-in", args["--session-id"] + ".jsonl")
    os.makedirs(os.path.dirname(path), exist_ok=True)

    def record(kind, message):
        with open(path, "a") as f:
            f.write(json.dumps({"type": kind, "cwd": os.getcwd(), "timestamp": time.strftime("%Y-%m-%dT%H:%M:%S.000Z", time.gmtime()),
                                "message": message}) + "\n")

    with open(os.path.join(os.environ["CLAUDE_CONFIG_DIR"], "settings.json")) as f:
        stop = json.load(f)["hooks"]["Stop"][0]["hooks"][0]["command"]
    tty.setraw(0, termios.TCSANOW)
    turn = 0
    while True:
        rule = "\u2500" * 40
        sys.stdout.write("\x1b[?2004h\r\n%s\r\n\u276f \r\n%s\r\n  bypass permissions on\r\n" % (rule, rule))
        sys.stdout.flush()
        text = read_message()
        turn += 1
        record("user", {"role": "user", "content": text})
        command = re.search(r"\S+/command\.txt", text)
        report = re.search(r"report to (\S+?)[.,] ", text)
        if command and "no proof" not in text:
            with open("proof.sh", "w") as f:
                f.write("grep -q repaired rehearsal.txt cart.py\n")
            shell = "git add -A && git commit -q -m proof && echo %s >> cart.py && git commit -qam fix"
            if "edits code" in text:
                shell = "echo x >> cart.py && " + shell
            subprocess.run(shell % ("other" if "broken fix" in text else "repaired"), shell=True)
            with open(command.group(0), "w") as f:
                f.write("sh proof.sh\n")
        elif command:
            pass
        elif report:
            with open(report.group(1), "w") as f:
                f.write("VERDICT: %s\ncart.py:1 is wrong\n" % ("fix" if turn == 1 else "clean"))
        else:
            with open("rehearsal.txt", "a") as f:
                f.write("turn %d\n" % turn)
            subprocess.run("git add rehearsal.txt && git commit -q -m 'rehearsal'", shell=True)
        record("assistant", {"id": "%s-%d" % (args["--session-id"], turn), "model": args["--model"], "role": "assistant",
                             "content": [{"type": "text", "text": "I did the work."}],
                             "usage": {"input_tokens": 250_000, "output_tokens": 0}})
        time.sleep(1)
        with open(re.search(r"done into the file (\S+)", text).group(1), "w") as f:
            f.write("done\n")
        subprocess.run(stop, shell=True, input=json.dumps({"session_id": args["--session-id"]}), universal_newlines=True)


if __name__ == "__main__":
    main()
