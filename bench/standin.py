#!/usr/bin/env python3
"""Stands in for Claude Code in `runner.py --rehearse`: no model, no cost, the same terminal behaviour.

It takes a pasted message, writes a transcript with token counts, commits a line when it is asked to build
or fix, writes a report when it is asked to review, writes the last file, and runs the Stop hook. Asked to
prove a claim, it commits a proof and a fix; a claim that says "broken fix", "no proof" or "edits code" gets that.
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


def main():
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
