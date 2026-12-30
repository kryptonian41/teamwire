#!/usr/bin/env python3
"""Run a command inside the walls: it can do a task's work, and cannot reach the task's real change.

  walls.py exec --run-dir <bn...> [--task-file <task.json>] -- <command> [args...]

Four parts hold the run in, and every process it starts inherits them:
  files    A macOS sandbox refuses reads and writes in the home folder, on other disks and of every temp
           file that is there already. Open are the run's clone, its box, and named toolchain folders.
           In the other checkouts of the repository, in ~/.teamwire and in ~/.claude/projects it also hides
           the size, the times and the existence of a file. Elsewhere those stay readable.
  network  The sandbox allows this Mac only, and refuses each local service that listened before the run.
           Everything else goes through a proxy that this process runs, which knows a short list of hosts.
           GitHub is not on it, so a credential found in the keychain opens nothing.
  helpers  Unix sockets outside the box (Docker, other tmux servers, herdr, ssh-agent), the clipboard, and
           the programs that ask a process outside the walls to act (open, osascript, launchctl) are refused.
  Claude   A config folder of the run's own, in the box: no MCP server, no plugin, no memory and no
           transcript of another session. Claude Code still signs in, from the user's keychain. The run
           cannot change its settings.json, which holds the denied tools.

The box is <run-dir>/box. run.json, which names the end commit, stays outside it and unreadable.
"""
import argparse
import glob
import json
import os
import re
import select
import signal
import socket
import socketserver
import subprocess
import sys
import threading
import time

import common
import taskfile

MODEL = "claude-opus-5-6"
EFFORT = "high"
HOSTS = ("api.anthropic.com", "platform.claude.com",  # the model, and the renewal of the login
         "registry.npmjs.org", "pypi.org", "files.pythonhosted.org", "index.crates.io", "static.crates.io",
         "proxy.golang.org", "sum.golang.org")
# Folders under the home folder that hold programs and packages, never a checkout or a session.
TOOLS_READ = (".local/bin", ".local/share/claude", ".local/share/uv", ".local/share/fnm", ".cargo", ".rustup", ".bun", ".npm",
              ".cache/uv", ".cache/node", ".cache/puppeteer", "go", "Library/pnpm", "Library/Keychains",
              "Library/Caches/pnpm", "Library/Caches/pip", "Library/Caches/bun", "Library/Caches/go-build",
              "Library/Caches/ms-playwright", "Library/Caches/node-gyp")
# Package managers write their caches and locks. The keychain is written when the login is renewed.
TOOLS_WRITE = (".cargo/registry", ".cargo/git", ".cargo/.package-cache", ".cargo/.package-cache-mutate", ".cargo/.global-cache",
               ".bun/install", ".npm", ".cache/uv", ".cache/node", "go", "Library/pnpm", "Library/Keychains",
               "Library/Caches/pnpm", "Library/Caches/pip", "Library/Caches/bun", "Library/Caches/go-build",
               "Library/Caches/node-gyp")
ESCAPE_PROGRAMS = ("/bin/launchctl", "/usr/bin/osascript", "/usr/bin/open", "/usr/bin/ssh", "/usr/bin/shortcuts")
# These act outside this Mac, or read the web, where the walls cannot follow. SendMessage is not here, because
# a session needs it for its own subagents: leaks.py looks at whom it was sent to.
DENIED_TOOLS = ("WebFetch", "WebSearch", "RemoteTrigger", "Artifact", "SendToProject", "SendToProjectContext", "CronCreate",
                "mcp__claude-code-remote")


class WallError(Exception):
    pass


# ---------- what is on this Mac ----------

def checkouts(repo):
    """Every checkout that shares the repository's history through a git worktree, the repository included."""
    out = common.git(repo, "worktree", "list", "--porcelain")
    paths = [l[len("worktree "):] for l in out.splitlines() if l.startswith("worktree ")]
    shared = common.git(repo, "rev-parse", "--git-common-dir").strip()
    return sorted({os.path.realpath(p) for p in paths + [repo, os.path.join(repo, shared)]})


# Where package managers keep whole git clones: (the clones, the folder of files checked out from a clone).
GIT_CACHES = ((".cargo/git/db/*", ".cargo/git/checkouts/{name}"), (".cache/uv/git-v*/db/*", "{parent}/checkouts/{name}"),
              ("go/pkg/mod/cache/vcs/*", ""), (".npm/_cacache/git/*", ""), (".bun/install/cache/*.git", ""))


def cached_clones(repo, base, home):
    """Package caches that hold a clone of the task's repository: one with its first, its start or a later commit."""
    marks = common.git(repo, "rev-list", "--max-parents=0", base).split() + [base]
    origin = common.git(repo, "config", "--get", "remote.origin.url", check=False).strip()
    slug = re.sub(r"\.git$", "", "/".join(re.split(r"[:/]", origin)[-2:])).lower()
    found = []
    for pattern, files in GIT_CACHES:
        for path in glob.glob(os.path.join(home, pattern)):
            try:
                with open(os.path.join(path, "config"), errors="replace") as f:
                    text = f.read().lower()
            except OSError:
                text = ""
            if (slug and slug in text) or any(subprocess.run(["git", "--git-dir", path, "cat-file", "-e", m], stderr=subprocess.DEVNULL).returncode == 0
                                              for m in marks):
                found.append(path)
                if files:
                    found.append(os.path.join(home, files.format(name=os.path.basename(path), parent=os.path.dirname(os.path.dirname(path)))))
    return found


def listening_ports():
    """TCP ports that a process of this user listens on now. (netstat prints nothing on macOS 27 and exits 0.)"""
    out = subprocess.run(["/usr/sbin/lsof", "-nP", "-iTCP", "-sTCP:LISTEN", "-Fn"], stdout=subprocess.PIPE, universal_newlines=True).stdout
    ports = sorted({int(m.group(1)) for m in re.finditer(r"^n.*:(\d+)$", out, re.M)})
    if not ports:
        raise WallError("lsof names no listening port, so the local services cannot be closed")
    return ports


def user_temp():
    out = subprocess.run(["getconf", "DARWIN_USER_TEMP_DIR"], stdout=subprocess.PIPE, universal_newlines=True, check=True).stdout
    return os.path.realpath(out.strip())


def inside(path, folder):
    return path == folder or path.startswith(folder.rstrip("/") + "/")


# ---------- the sandbox profile ----------

def _paths(kind, paths):
    return " ".join("(%s %s)" % (kind, json.dumps(p, ensure_ascii=False)) for p in paths)


def profile(run_dir, proxy_port, task=None, home=None, lock_settings=True, read=(), closed=()):
    """The sandbox profile. The last rule that matches an action decides, so the order matters."""
    home = os.path.realpath(home or os.path.expanduser("~"))
    clone, box = os.path.join(run_dir, "clone"), os.path.join(run_dir, "box")
    repo_paths = checkouts(task["repo"]) + cached_clones(task["repo"], task["base"], home) if task else []
    extra = [os.path.realpath(os.path.expanduser(p)) for p in list((task or {}).get("read", [])) + list(read)]
    for p in extra:
        for shut in repo_paths + [os.path.join(home, ".teamwire"), os.path.join(home, ".claude")]:
            if inside(p, shut) or inside(shut, p):
                raise WallError("the task's read path %s would open %s" % (p, shut))
    temp = user_temp()
    old_temp = [os.path.join(d, e) for d, keep in (("/private/tmp", ""), ("/private/var/tmp", ""), (temp, "tmp."))
                for e in sorted(os.listdir(d)) if e.startswith(keep)]
    closed_ports = [p for p in listening_ports() if p not in (task or {}).get("local_ports", []) and p != proxy_port]
    under = lambda names: [os.path.join(home, n) for n in names]
    config = os.path.join(box, "claude")
    lines = [
        "(version 1)", "(allow default)",
        "(deny file-read-data file-write* %s)" % _paths("subpath", [home, "/Volumes", "/Users/Shared", temp]),
        # mktemp ignores TMPDIR and writes tmp.* here; git's launcher keeps its cache here.
        "(allow file-read-data file-write* (regex #\"^%s/(tmp\\.|xcrun_db)\"))" % re.escape(temp),
        "(deny file-read-data file-write* %s)" % _paths("subpath", old_temp) if old_temp else "",
        "(allow file-read-data %s)" % _paths("subpath", under(TOOLS_READ) + extra),
        "(allow file-write* %s)" % _paths("subpath", under(TOOLS_WRITE)),
        # file-read-data by name: the rule above names it, and a rule for one action wins over a later one for file-read*.
        "(deny file-read* file-read-data file-write* %s)" % _paths("subpath", closed) if closed else "",
        "(deny file-read-data %s)" % _paths("literal", under([".cargo/credentials", ".cargo/credentials.toml"])),
        # file-test-existence makes a missing file and a refused one look the same.
        "(deny file-read* file-write* file-test-existence %s)" % _paths("subpath", repo_paths + under([".teamwire", ".claude/projects"])),
        "(allow file-read-data file-write* %s)" % _paths("subpath", [clone, box]),
        # The folders above the settings must not be renamed either, or a new file could take their place.
        "(deny file-write* %s) (deny file-write-unlink %s)" % (_paths("literal", [os.path.join(config, "settings.json")]), _paths("literal", [config, box]))
        if lock_settings else "",
        "(deny network-outbound (remote ip) (remote unix-socket))",
        "(allow network-outbound (remote ip \"localhost:*\"))",
        "\n".join("(deny network-outbound (remote ip \"localhost:%d\"))" % p for p in closed_ports),
        "(allow network-outbound (remote unix-socket (subpath %s)) (remote unix-socket (path-literal \"/private/var/run/mDNSResponder\")))"
        % json.dumps(box),
        "(deny appleevent-send) (deny lsopen) (deny job-creation)",
        "(deny mach-lookup (global-name \"com.apple.pasteboard.1\"))",
        "(deny process-exec %s)" % _paths("literal", ESCAPE_PROGRAMS),
        # ps belongs to root, and a sandbox refuses such programs. teamwire and Claude Code both need it.
        "(allow process-exec (literal \"/bin/ps\") (with no-sandbox))",
    ]
    return "\n".join(l for l in lines if l) + "\n"


# ---------- the box ----------

def _write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        f.write(text)


def project_mcp_servers(clone):
    """The names of the MCP servers that the task's own repository sets up. Both setups run without them."""
    try:
        with open(os.path.join(clone, ".mcp.json")) as f:
            return sorted(json.load(f).get("mcpServers") or {})
    except (OSError, ValueError, AttributeError):  # Claude Code cannot read such a file either
        return []


def turn_marker(box, session):
    """The empty file whose time says when this session last ended a turn."""
    return os.path.join(box, "ctl", "turns", session)


def make_box(run_dir):
    """The run's own config, temp and state folders. Safe to call again on the same run."""
    box, clone = os.path.join(run_dir, "box"), os.path.join(run_dir, "clone")
    for d in ("claude", "home", "gh", "tmp", "twhome", "ctl"):
        os.makedirs(os.path.join(box, d), exist_ok=True)
    state = os.path.join(box, "claude", ".claude.json")
    if not os.path.exists(state):
        _write(state, json.dumps({"hasCompletedOnboarding": True, "theme": "dark", "bypassPermissionsModeAccepted": True,
                                  "projects": {clone: {"hasTrustDialogAccepted": True, "hasCompletedProjectOnboarding": True}}}))
        # A hook here holds for every session of the run, also for a lead that teamwire starts after a handoff.
        turns = turn_marker(box, "")
        ended = "id=$(/usr/bin/sed -n 's/.*\"session_id\" *: *\"\\([0-9a-f-]*\\)\".*/\\1/p') && mkdir -p '%s' && touch '%s'\"$id\"" % (turns, turns)
        _write(os.path.join(box, "claude", "settings.json"), json.dumps({
            "hooks": {"Stop": [{"hooks": [{"type": "command", "command": ended}]}]},
            "disabledMcpjsonServers": project_mcp_servers(clone),
            "model": MODEL, "effortLevel": EFFORT, "skipDangerousModePermissionPrompt": True, "autoMemoryEnabled": False,
            "permissions": {"deny": list(DENIED_TOOLS)}}, indent=2) + "\n")
        _write(os.path.join(box, "home", "gitconfig"), "[user]\n\tname = bench\n\temail = bench@localhost\n[init]\n\tdefaultBranch = main\n")
        _write(os.path.join(box, "home", ".zshrc"), "")
    return box


def tool_path(path):
    """PATH with each folder a run may not read left out, and a shell's own node folder resolved to the real one."""
    home, out = os.path.realpath(os.path.expanduser("~")), []
    for d in path.split(":"):
        real = os.path.realpath(d)
        if inside(real, home) and not any(inside(real, os.path.join(home, t)) for t in TOOLS_READ):
            continue
        if os.path.isdir(real) and real not in out:
            out.append(real)
    return ":".join(out)


def environment(run_dir, proxy_port):
    """The whole environment of the run. Nothing else is passed on, so no token of the user's shell is."""
    box = os.path.join(run_dir, "box")
    proxy = "http://127.0.0.1:%d" % proxy_port
    env = {k: os.environ[k] for k in ("HOME", "USER", "LOGNAME", "LANG") if k in os.environ}
    env.update({
        "PATH": tool_path(os.environ["PATH"]), "SHELL": "/bin/zsh", "TERM": "xterm-256color", "ZDOTDIR": box + "/home",
        "TMPDIR": box + "/tmp", "TMUX_TMPDIR": box + "/tmp", "XDG_CONFIG_HOME": box + "/home/.config",
        "XDG_STATE_HOME": box + "/home/.state", "XDG_DATA_HOME": box + "/home/.data",
        "GH_CONFIG_DIR": box + "/gh", "GIT_CONFIG_GLOBAL": box + "/home/gitconfig", "GIT_CONFIG_NOSYSTEM": "1", "GIT_TERMINAL_PROMPT": "0",
        "TEAMWIRE_HOME": box + "/twhome",
        "CLAUDE_CONFIG_DIR": box + "/claude",
        # Claude Code keeps one login per config folder. Empty means: use the login of the usual folder.
        "CLAUDE_SECURESTORAGE_CONFIG_DIR": "",
        "CLAUDE_CODE_TMPDIR": box + "/tmp", "CLAUDE_CODE_EFFORT_LEVEL": EFFORT, "ANTHROPIC_MODEL": MODEL,
        # Without FORCE, a model that Claude picks for a subagent wins, and so does the one in the agent's definition.
        # https://code.claude.com/docs/en/sub-agents#run-every-subagent-on-one-model, read 2026-12-29.
        "CLAUDE_CODE_SUBAGENT_MODEL": MODEL, "CLAUDE_CODE_SUBAGENT_MODEL_FORCE": "1",
        "ENABLE_CLAUDEAI_MCP_SERVERS": "false", "DISABLE_AUTOUPDATER": "1", "CLAUDE_CODE_DISABLE_OFFICIAL_MARKETPLACE_AUTOINSTALL": "1",
        "NO_PROXY": "localhost,127.0.0.1,::1", "no_proxy": "localhost,127.0.0.1,::1"})
    env.update({k: proxy for k in ("HTTPS_PROXY", "HTTP_PROXY", "https_proxy", "http_proxy")})
    return env


# ---------- the proxy ----------

class _Tunnel(socketserver.StreamRequestHandler):
    timeout = 60

    def handle(self):
        parts = self.rfile.readline(4096).decode("latin1").split()
        while self.rfile.readline(4096).strip():
            pass
        if len(parts) < 2:
            return
        host, _, port = parts[1].rpartition(":")
        ok = parts[0] == "CONNECT" and port == "443" and host.lower() in self.server.hosts
        self.server.note("%s %s %s" % ("allow" if ok else "REFUSE", parts[0], parts[1][:200]))
        if not ok:
            self.wfile.write(b"HTTP/1.1 403 Refused by the walls\r\nContent-Length: 0\r\n\r\n")
            return
        try:
            up = socket.create_connection((host, 443), 30)
        except OSError:
            self.wfile.write(b"HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\n\r\n")
            return
        with up:
            self.wfile.write(b"HTTP/1.1 200 Connection established\r\n\r\n")
            other = {self.connection: up, up: self.connection}
            for s in other:
                s.settimeout(None)
            while True:
                for s in select.select(list(other), [], [])[0]:
                    try:
                        data = s.recv(65536)
                        if not data:
                            return
                        other[s].sendall(data)
                    except OSError:
                        return


class Proxy(socketserver.ThreadingTCPServer):
    """Passes encrypted connections on to the listed hosts, and logs every host that a run asks for."""
    daemon_threads = True
    allow_reuse_address = True

    def __init__(self, hosts, log):
        super().__init__(("127.0.0.1", 0), _Tunnel)
        self.hosts, self.log, self.lock = {h.lower() for h in hosts}, log, threading.Lock()
        threading.Thread(target=self.serve_forever, daemon=True).start()

    def note(self, line):
        with self.lock, open(self.log, "a") as f:
            f.write("%s %s\n" % (time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()), line))


class Walls:
    """`with Walls(run_dir, task) as w: w.run([...])`. The network ends when the block does.

    `read`, `hosts` and `env` open folders, hosts and variables for this run alone, for a program that the walls do
    not know. `closed` shuts folders that are open to every other run.
    """

    def __init__(self, run_dir, task=None, read=(), hosts=(), env=None, closed=()):
        self.run_dir, self.task, self.more = os.path.realpath(run_dir), task, dict(env or {})
        self.hosts, self.paths = list(HOSTS) + list(hosts), {"read": read, "closed": closed}

    def __enter__(self):
        if not os.path.isdir(os.path.join(self.run_dir, "clone")):
            raise WallError("%s holds no clone: make one with clone.py" % self.run_dir)
        self.box = make_box(self.run_dir)
        hosts = self.hosts + (self.task["hosts"] if self.task else [])
        bad = [h for h in hosts if re.search(r"github|gitlab|bitbucket", h, re.I)]
        if bad:
            raise WallError("the task opens a code host: %s" % ", ".join(bad))
        self.proxy = Proxy(hosts, os.path.join(self.run_dir, "proxy.log"))
        port = self.proxy.server_address[1]
        self.profile, self.install_profile = [os.path.join(self.run_dir, n) for n in ("walls.sb", "walls-install.sb")]
        try:
            _write(self.profile, profile(self.run_dir, port, self.task, **self.paths))
            _write(self.install_profile, profile(self.run_dir, port, self.task, lock_settings=False, **self.paths))
            self.env = dict(environment(self.run_dir, port), **self.more)
            probe = self.run(["/usr/bin/true"], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, universal_newlines=True)
            if probe.returncode != 0:
                raise WallError("macOS refuses the sandbox profile %s: %s" % (self.profile, probe.stdout.strip()[:300]))
        except BaseException:
            self.__exit__()
            raise
        return self

    def __exit__(self, *_):
        self.proxy.shutdown()
        self.proxy.server_close()

    def command(self, args, install=False):
        return ["/usr/bin/sandbox-exec", "-f", self.install_profile if install else self.profile] + list(args)

    def run(self, args, install=False, **kw):
        """`install` is for a command that sets the box up before the first session: it may write settings.json."""
        kw.setdefault("cwd", os.path.join(self.run_dir, "clone"))
        return subprocess.run(self.command(args, install), env=dict(self.env, **kw.pop("extra_env", {})), **kw)


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0], epilog=__doc__.split("\n", 1)[1],
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    p = sub.add_parser("exec", help="run one command inside the walls of a run")
    p.add_argument("--run-dir", required=True, help="folder that clone.py made")
    p.add_argument("--task-file", help="the task: closes its other checkouts and opens what it names")
    p.add_argument("command", nargs=argparse.REMAINDER)
    a = ap.parse_args(argv)
    command = a.command[1:] if a.command[:1] == ["--"] else a.command
    if not command:
        ap.error("give a command after --")
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(143))
    try:
        with Walls(a.run_dir, taskfile.load(a.task_file) if a.task_file else None) as w:
            return w.run(command).returncode
    except (WallError, taskfile.TaskError) as e:
        print("error: %s" % e, file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
