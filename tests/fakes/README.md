# teamwire-fakes

Test doubles for the three adapter traits and the clock, two fake programs
(`fake-herdr`, `fake-claude`), and the contract suites every adapter must pass.
Every later test runs on these. Nothing here touches the real `~/.claude`,
`~/.teamwire`, `herdr` or `claude`.

| Item | Kind | Use |
| --- | --- | --- |
| `TestHome` | helper | A fresh `TEAMWIRE_HOME` in a temporary directory. |
| `FakeClock` | in-process `Clock` | Time moves when the test says. `advance`, `sleep_and_wake` (wall clock jumps, monotonic does not), `set_wall`. |
| `FakePlatform` | in-process `Platform` | Environments and start times per pid, free space, network-filesystem flag, a scripted `fetch` body per URL, a sleep hold that records start and release (`hold_events`). It writes real files, so give it a temporary directory. |
| `FakeHarness` | in-process `Harness` | Sessions, pids, liveness; switchable capabilities (`set_caps`); a background caller; a listing failure. No lead setup unless built `with_lead_setup`. |
| `FakeLeadSetup` | in-process `LeadSetup` | Files in `<home>/fake-lead/` written through the platform it is given; its program's `add` and `remove` only flip `is_registered`. `as_default_lead`, `with_program`. |
| `FakeHost` | in-process `Host` | Places in a map; scripted faults per method. `close` leaves a place whose agent name is not the expected one and returns `NotFound`. `spawn` refuses a name that a live place holds with `BadArgument` and a detail starting `agent_name_taken:`; a place in state `Gone` holds no live agent. |
| `NoTmuxConfig` | wrapper `Platform` | The real platform it wraps, except that every `tmux` call gets `-f /dev/null`. A test's private tmux server then never reads the user's `~/.tmux.conf`, whose plugins can make a server start slow enough to time out. |
| `fake-herdr`, `fake-claude` | binaries | See below. |
| `contract::*` | suites | See below. |

Every in-process fake keeps a `CallLog` (`fake.log()`): each call with its
`CallKind::Read` or `Write`, so a test can assert "the watch made only read
calls" (`log.count(CallKind::Write) == 0`).

## Faults on the in-process fakes

- `FakeHost::inject(op, Fault, times)` and `inject_always(op, Fault)`, where
  `op` is a method name (`"spawn"`, `"submit"`, `"state"`, `"occupant"`,
  `"read_tail"`, `"send_keys"`, `"close"`, `"list"`, `"live_agent_names"`,
  `"split_run"`, `"close_pane"`).
  `Fault::Fail(HostError)` (any `HostErrorCode`), `Fault::Hang` (returns
  `Timeout`, changes nothing), `Fault::AcceptedButFail(HostError)` (does the
  work, then reports failure), `Fault::WrongOccupant(Occupant)`,
  `Fault::ChangeOccupantAfter(Occupant)` (the occupant changes between two
  calls). Busy twice then success is `inject("spawn", Fail(Busy), 2)`.
  A place `split_run` made has no name, so `list` and `live_agent_names`
  leave it out, as herdr and tmux do; `split_request_of` gives its request.
- `FakePlatform`: `set_started` (a pid's start time; unknown until set),
  `reuse_pid` (a new process, with a new start time, got a pid),
  `fail_env_reads`, `set_free_bytes` (low disk),
  `set_network_fs`, `fail_writes` (full disk), `queue_run` (the next `run`
  result), `set_fetch` (the body or error `fetch` returns for one URL; an
  unscripted URL is `NotFound`, and `fetched` lists every URL asked for),
  `add_external_hold`, `reuse_hold_pid`, `end_hold_process`,
  `fail_hold_start`; `FakePlatform::without_sleep_hold()` is the Linux shape.
- `FakeHarness`: `add_session` with `Liveness::Dead`, two pids for one
  session, `set_background_caller`, `fail_listing`, `set_caps` (for example
  `turn_end_hook: false`), `fail_lead_start`, `set_lead_start_drops` (old
  arguments a fresh lead's command line leaves out), `set_lead_start_notes`,
  `set_lead_start_env` (caller variables `lead_start_env` names; each one set
  gives `--caller-env-set=<name>` before the prompt) and
  `put_caller_env_after_prompt` (that word after the prompt instead);
  `lead_starts` lists each request.

## Contract suites

`teamwire_fakes::contract::{host_contract, harness_contract, platform_contract,
lead_setup_contract}` each take one setup record, run every rule that all adapters share, and panic
with `contract violated: <rule>` on the first broken rule. A suite never
assumes a product: it checks only what the trait promises. Each caller builds
the setup; the suite makes and closes its own places.

### `host_contract(&HostSetup)`

`HostSetup::new(host, &request)` where `request: Fn(&Address) -> SpawnRequest`
returns the request for one new place (the program must keep running until
the place is closed). Fields to adjust: `timeout` (default 10 s),
`echoes_input` (true when the program echoes typed text, so the suite can look
for it in `read_tail`), `lists_agent_names` (false for a host without named
agents), `refuses_live_names` (default true: the suite checks that `spawn` refuses a name a live place holds), `screen_attempts`.

T05, the herdr adapter against `fake-herdr`:

```rust
let mut env = FakeHerdrEnv::new()?;                  // private state, PATH with the fakes first
env.set_script(&ClaudeScript::default())?;           // what the started fake-claude does
let settings = env.write_file("settings.json", r#"{"env":{},"hooks":{}}"#)?;
let herdr = Herdr::new(platform_that_runs_with(env.env()), /* .. */);
let request = |name: &Address| SpawnRequest {
    name: name.clone(), title: "contract".into(), team_title: "Demo team".into(), generation: 1,
    cwd: env.root().into(),
    argv: vec!["-n".into(), name.as_str().into(), "--settings".into(), settings.display().to_string()],
    env: vec![],
};
let mut setup = HostSetup::new(&herdr, &request);
setup.echoes_input = true;
host_contract(&setup);
```

`platform_that_runs_with(env.env())` means: the `Platform` the adapter calls
`run` on starts `herdr` with exactly `env.env()` (`PATH`, `FAKE_HERDR_*`,
`TEAMWIRE_CLAUDE_DIR`), and `PATH` finds the fake because `FakeHerdrEnv`
installed a `herdr` link first.

T16, the tmux adapter against a real tmux on a private socket:

```rust
let socket = format!("teamwire-test-{}", std::process::id());
let tmux = Tmux::new(platform).with_socket(&socket); // tmux -L <socket>
let request = |name: &Address| SpawnRequest {
    name: name.clone(), title: "contract".into(), team_title: "Demo team".into(), generation: 1,
    cwd: dir.path().into(),
    argv: vec!["cat".into()], env: vec![],
};
let mut setup = HostSetup::new(&tmux, &request);
setup.echoes_input = true;          // a terminal running cat echoes what is typed
setup.lists_agent_names = false;    // if the adapter has no agent names
host_contract(&setup);
```

Caller notes. herdr picks the program by `--kind`, so the herdr adapter
passes only `argv[1..]` after `--` (`FakeHarness::launch_spec` puts
`fake-claude` at `argv[0]`; the README request above leaves the program word
out for that reason). With tmux 3.7c, `display-message -p -t <unknown>` exits 0
with empty output, so map it to `NotFound`; closing the last window of a
private server stops the server, so `list` then reports "no server running".

### `harness_contract(&HarnessSetup)`

The caller builds the harness with its files and directories in a temporary
directory, then fills: `member` (a `MemberLaunch` whose `identity` holds a
secret-named value such as `TEAMWIRE_TOKEN`; the suite checks the token
reaches the member only through the channel the harness declares, that a
file holding it is mode 0600 or tighter, and that `Debug` hides it),
`turn_end_stdin` and `turn_end_session` (one valid hook input and the session
it names), `prompt_screen` and `dialog_screen` (text the real harness shows),
`live_session` (a session the harness knows is running; `None` skips the
liveness rules), `unknown_session`, `timeout`.

T06, the Claude adapter with its paths in a temporary directory:

```rust
let mut env = FakeHerdrEnv::new()?;                  // owns a temporary home and claude dir
// Point the adapter's session directory at env.claude_dir() (its `sessions/`
// holds the files fake-claude writes), and give it a platform that runs
// `herdr` with env.env(). Start a member with fake-herdr (`env.run(&["agent",
// "start", ..])`) and read its id from env.session_files().
let claude = ClaudeCode::new(/* sessions dir: */ env.claude_dir().join("sessions"), platform);
let setup = HarnessSetup {
    harness: &claude,
    member: member_launch(&member_dir),              // identity has TEAMWIRE_TOKEN
    turn_end_stdin: br#"{"session_id":"member-1","stop_hook_active":false}"#.to_vec(),
    turn_end_session: SessionId::parse("member-1")?,
    prompt_screen: "ready\n> ".into(),               // what real Claude shows at its prompt
    dialog_screen: PLAIN_TRUST_TEXT.into(),           // the real dialog title
    live_session: Some(session_started_by_fake_claude),
    unknown_session: SessionId::parse("never-heard-of")?,
    timeout: Duration::from_secs(5),
};
harness_contract(&setup);
```

`fake-claude` (started with `TEAMWIRE_CLAUDE_DIR` set to the same directory the
adapter reads) writes the session file `live_session` refers to.

`harness_contract` requires every file in `launch_spec().files` to be under
`member.member_dir` (`settings.json` and `mcp.json` go there). The contract
and brief files are not in `files`: launch writes them itself.

A harness with a lead setup must build a fresh lead's command line
(`lead_start`, ADR 0051): the prompt is the last word, a chosen session id is
in it, the old session's id is not, nothing is dropped when there are no old
arguments, and `capabilities().load_skill` is not empty. With every
variable its `lead_start_env` names marked as set in the caller, the prompt
is still the last word and unchanged. Each note is one non-empty line with no
secret. A harness with no lead setup may answer `unsupported`.

### `platform_contract(&PlatformSetup)`

Fields: `platform`, `dir` (an empty scratch directory), `live_pid` (a running
process; the test's own pid is fine), `dead_pid` (a reaped child, or `None`),
`env_probe` (`EnvProbe { pid, var, value }`: a process and a variable it was started with; the test's own pid and `PATH` work everywhere), `run_cases` (`RunCase::unix_standard()` for a real
Unix platform, or empty), `hold_lead` (the pid a sleep hold protects; used
only when the platform has a hold). `hold_lead` must be a process the caller
started and keeps alive until the suite returns (a child running `sleep`):
a real hold watches it and ends with it. The suite compares the hold's pid,
not `owned` (a process list cannot say who started a hold, so `MacOs` reports
`owned: false`), and it releases the hold it started on every path, also when
a rule fails first.

T03, the macOS platform against the real OS:

```rust
let dir = tempfile::tempdir()?;
// The hold's lead: a child the test started and keeps alive.
let mut child = std::process::Command::new("sleep").arg("30").spawn()?;
let mut dead = std::process::Command::new("true").spawn()?;
dead.wait()?;
// Probe the test's own pid. Do not probe `sleep`, `sh` or another Apple-signed
// binary: MacOs::env_of refuses those with PermissionDenied. PATH is set.
let own = Pid::new(std::process::id());
let platform = MacOs;                                // a unit struct
platform_contract(&PlatformSetup {
    platform: &platform,
    dir: dir.path(),
    live_pid: Pid::new(std::process::id()),
    dead_pid: Some(Pid::new(dead.id())),
    env_probe: Some(EnvProbe { pid: own, var: "PATH".into(),
                               value: std::env::var("PATH")? }),
    run_cases: RunCase::unix_standard(),
    hold_lead: Pid::new(child.id()),
});
child.kill()?;
```

### `lead_setup_contract(&LeadSetupSetup)`

Fields: `setup` (the `LeadSetup`), `platform` (the `FakePlatform` it was
built on), `home` (an empty state directory, apart from the harness's own
directory), `command` and `shared_skill`. The suite checks a fresh setup end to end
without running the program: missing status, a plan that writes nothing,
files only under `home`, steps that run only
`setup.program()`, a write failure and a failing program each stopping
`apply` with what was done named, a second plan without the written files,
and an uninstall that deletes them (ADR 0031).

The in-process fakes pass their own suites in `tests/fakes/tests/contract.rs`
and `tests/fakes/tests/lead_setup_fake.rs`; those files also show a fake that
breaks a rule making the suite fail.

## `fake-herdr`

A stand-in for the `herdr` command line. Build with
`cargo build -p teamwire-fakes --bins`. In a test, do not run it by hand:
`FakeHerdrEnv` (private state directory, environment, fault and script files,
log reader) and `FakeBins` / `FakeBinDir` (a bin directory where `herdr` and
`claude` are links to the fakes, and a `PATH` of that directory plus
`/usr/bin:/bin:/usr/sbin:/sbin`) do the setup. `FakeBins::ensure()` builds the
binaries once per process, so any crate's tests can use them. With
`TEAMWIRE_FAKES_PREBUILT=1` it skips that build and uses the binaries beside
the test executable. Set the variable only right after a workspace build,
as `scripts/gate.sh` does. A binary older than any source file in the
dep-info file cargo wrote beside it (`<binary>.d`) is refused with a message
that names the file. `teamwire_cli()` does the same for the real `teamwire`
binary, which the end-to-end and crash tests run. `FakeBinDir`
refuses to build a `PATH` that could reach a real `herdr` or `claude`.

Commands (herdr's own names and flags): `agent start|prompt|get|list|read|send-keys`,
`pane close|list|get|rename|split|run`, `workspace create|get|list|rename`,
`tab create|rename`. Output is herdr's envelope: success is
`{"id":"cli:agent:get","result":{..,"type":"agent_info"}}` on stdout, exit 0;
failure is `{"error":{"code":..,"message":..},"id":"cli:agent:get"}` on stderr,
exit 1. A syntax error (wrong number of operands, `--kind` or `--pane` missing
on `agent start`, an unknown command) prints herdr's usage text
(`usage: herdr agent get <target>`, `missing required --kind`,
`unknown command: ..`) on stderr and exits 2, before the call reaches the
state or the log. So does a flag the real command lacks (`agent list
--no-such-flag`) and a value outside herdr 0.9.3's set (`agent read --source`
takes `visible`, `recent`, `recent-unwrapped` or `detection`; `--format` takes
`text` or `ansi`; `--until` takes a status). `agent read` also accepts
`--strip-ansi`, which herdr's help does not list. The info objects (`AgentInfo`, `PaneInfo`, `TabInfo`,
`WorkspaceInfo`) carry the fields of `herdr api schema --json` (protocol 22).
Result types: `agent_started` (with `argv`), `agent_info`, `agent_list`,
`agent_prompted`, `pane_info`, `pane_list`, `workspace_created|info|list`,
`tab_created|info`, and `ok` for `send-keys` and `pane close`. `pane run`
prints nothing and exits 0, as real herdr 0.9.5 does. Exit 2 with code `fake_misconfigured` on stderr
means the fake itself is broken: no `FAKE_HERDR_STATE`, or a `FAKE_HERDR_FAULTS`
file that is missing, is not valid JSON, or has a key the fake does not know.

`agent start <name> --kind claude --pane <pane> [--timeout ms] -- <claude args>`
starts `fake-claude` (or `$FAKE_CLAUDE_BIN`) in the pane with a **cleared
environment**: only `PATH`, `HOME`, `TMPDIR`, every `FAKE_*` variable, plus
`FAKE_PANE_DIR`, `FAKE_PANE_ID` and `FAKE_CLAUDE_DIR` (its own
`TEAMWIRE_CLAUDE_DIR`, renamed), and the pane's own `HERDR_ENV=1`,
`HERDR_PANE_ID`, `HERDR_TAB_ID` and `HERDR_WORKSPACE_ID`, as real herdr sets
them (the locator reads `HERDR_PANE_ID` from the session's process). No
`TEAMWIRE_*` variable from the caller reaches the agent, so a member gets its
identity only through its `settings.json` `env`. Like herdr it waits until the agent is ready:
`agent_not_ready` (the agent stays running) when the agent shows a startup
dialog, `timeout` when it never becomes ready. It refuses a newline in an
argument (`invalid_agent_argument`), a second agent in a pane
(`agent_pane_busy`), a used name (`agent_name_taken`), a missing pane
(`agent_pane_not_found`), a `--timeout` of 3000 or less or above 300000
(`invalid_timeout`), and any kind but `claude` (`unsupported_agent_kind`).
`agent list` includes agents that have no name; the JSON then has no `name`
key. A test makes one with `FakeHerdrEnv::add_unnamed_agent()` (or
`herdr fake add-unnamed-agent`).

`agent prompt` refuses empty text with `empty_agent_prompt` first, and a
blocked agent with `agent_blocked` before typing. With
`--wait` it needs a state change (`working` or `blocked`) within
`FAKE_HERDR_WAIT_MS` (default 5000) or fails with `agent_prompt_stalled`, and
respects `--timeout` (`timeout`). `agent read --lines N` prints the last
lines of the agent's screen as plain text on stdout, with no JSON envelope
and no final newline. Real herdr 0.9.0 does the same: `agent read` is the one
command it answers without JSON. `agent send-keys` accepts
`enter esc tab backspace up down left right ctrl+c` and single characters and
refuses others with `invalid_key`. After a turn the agent's `agent_status` is
`done` (not `idle`) until the next turn; `interactive_ready` is true for
`idle`, `working` and `done`, false for `blocked` and `unknown`. Pane JSON
carries `agent`, `agent_session` and `agent_status` of the pane's agent, as
`team_parent.py` reads `pane list[].agent_session`. `agent get` reports `agent_session.value`
from the session file `fake-claude` wrote (else the id on its command line).
`pane close` ends the agent and, as herdr does, closes an emptied tab and an
emptied workspace.

`pane split <pane> [--cwd PATH] [--env KEY=VALUE]... [--no-focus]` adds a
pane to the split pane's tab and keeps its `--env` pairs; it ignores
`--direction` and `--ratio`. `pane run <pane> <command>...` joins its words
with spaces and starts `sh -c "exec <line>"` in the pane, with the
environment `agent start` gives plus the split's pairs. It records the
program as an unnamed `claude` agent, so `agent get <pane>` reports the
session `fake-claude` writes, as real herdr detects an agent a user started.
It refuses a line over 1,023 bytes with `command_too_long`: macOS refuses a
terminal line of 1,024 bytes, and real herdr rejects such a command first
(the code is the fake's own). It refuses a pane whose program still runs
with `fake_pane_occupied`, because the fake cannot type into a program.

Each call takes a kernel lock on `<state file>.lock` for as long as it works
on the state, and waits up to five seconds for it. The kernel frees the lock
when the process ends, so a killed call leaves nothing held. `agent start`
saves the state and gives the lock up while it waits for the agent to be
ready, so `agent list` and the other calls answer during a slow start.

Environment of `fake-herdr` itself:

| Variable | Meaning |
| --- | --- |
| `FAKE_HERDR_STATE` | Required. The JSON state file. Pane directories (`screen.txt`, `status.json`, `inbox`, `keys`) sit beside it. |
| `FAKE_HERDR_LOG` | Optional. One JSON line per call: `{"argv":[..],"kind":"read"\|"write","fault":null\|"error:<code>"\|"hang"\|"garbage"\|"stalled"\|"timed_out"}`. |
| `FAKE_HERDR_FAULTS` | Optional. The fault file. |
| `FAKE_HERDR_HANG_MS` | How long a `hang` fault sleeps (default 30000), then fails with `timeout`. |
| `FAKE_HERDR_WAIT_MS` | The no-activity limit for `agent prompt --wait` (default 5000). |
| `FAKE_HERDR_START_WAIT_MS` | The cap on waiting for a started agent to be ready (default 10000). |
| `FAKE_OWNER_LOCK` | The owner's lock file. `fake-herdr` passes it on to each agent, like every `FAKE_*` variable (see `fake-claude`). |
| `FAKE_CLAUDE_BIN` | The program `--kind claude` runs (default: `fake-claude` beside `fake-herdr`, else on `PATH`). |

The fault file, built with `HerdrFaults` or written by hand:

```json
{"rules": [
  {"cmd": "agent start", "times": 2, "action": {"error": {"code": "agent_pane_busy", "message": "busy"}}},
  {"cmd": "agent prompt", "target": "tw_demo_api", "times": 1, "action": "stalled"},
  {"cmd": "agent prompt", "target": "tw_demo_api", "times": 1, "action": "timed_out"},
  {"cmd": "pane list", "action": "hang"},
  {"cmd": "agent list", "action": "garbage"},
  {"cmd": "agent get", "target": "tw_demo_api", "action": {"error": {"code": "agent_not_found"}}}
]}
```

`cmd` is the two command words and may be left out to match any call;
`target` is the first operand (an agent name or pane id) and may be left out;
`times` counts firings across processes (the counts live in the state file)
and, when left out, means always. The first rule that matches and has
firings left wins. `stalled` is for `agent prompt --wait`: the text is typed
into the agent, then the call fails with `agent_prompt_stalled`, because
herdr's docs say a stall does not prove the prompt was not delivered. Without
`--wait` herdr never reports a stall, so the fake sends the prompt as usual.
The adapter passes no `--wait`; `timed_out` is the failure after typing that
it can reach: the text is typed, then the call fails with `timeout`. Both
rules only act on `agent prompt`, and a firing counts even when it had no
effect.

## `fake-claude`

One fake Claude Code session. Flags it reads: `--settings <file>`,
`--session-id <id>` or `--resume <id>`, `-n <name>`; it ignores the rest. It
refuses to start (exit 2) unless `TEAMWIRE_CLAUDE_DIR` or `FAKE_CLAUDE_DIR`
names a directory, so it can never write into the real `~/.claude`.

- It writes `<dir>/sessions/<pid>.json` with the keys the real file has
  (`pid`, `sessionId`, `cwd`, `startedAt`, `version`, `kind`, `entrypoint`,
  `name`, `status`, `updatedAt`, ..) and removes it when it exits cleanly.
  `status` takes the values Claude Code writes: `idle`, `busy` (during a turn)
  and `waiting` with `waitingFor: "input needed"` (at a dialog).
- It reads the `--settings` file: the `env` object is applied to every shell
  step and every hook it runs, as Claude Code does; `hooks.Stop[].hooks[].command`
  entries are the Stop hooks.
- Prompts arrive in `$FAKE_PANE_DIR/inbox` (when `fake-herdr` started it) or as
  lines on standard input. Until the agent takes a prompt from the inbox it
  shows its old status. Each status it writes to `status.json` carries
  `prompts`, the count it has taken, and the turn's first status already
  counts the new one. `FakeHerdrEnv::untaken_prompts()` compares that count
  with the inbox, so a test that waits for an idle agent can tell "idle"
  from "not started on its prompt yet". Each prompt is one turn: it echoes `> <prompt>`,
  runs the turn's steps, then runs each Stop hook with this JSON on stdin:
  `{"session_id","transcript_path","cwd","permission_mode":"bypassPermissions","hook_event_name":"Stop","stop_hook_active","prompt_id","background_tasks","last_assistant_message"}`.
  `background_tasks` is `[]` unless a script step sets tasks (see below). The
  list names tasks still running when the turn ended. A hook that exits
  2 (reason on stderr), prints `{"decision":"block","reason":..}`, or prints
  `{"hookSpecificOutput":{"additionalContext":..}}`, holds the turn: the reason
  is shown as `Stop hook feedback: ..`, the script's `on_hold` steps run, and
  the hooks run again with `stop_hook_active: true` (at most eight holds, as in
  Claude Code).
- `fake-claude agents --json` (also reached as `claude agents --json` through
  the installed `claude` link) prints a JSON array of the session files in
  `<dir>/sessions` and starts no session. It reads only `<pid>.json` files,
  never the hidden temporary file of a session file being written. An
  interactive row carries its state under `status`, a background row
  (`"kind": "bg"` in its file) under `state`; add a background row with
  `FakeHerdrEnv::add_session_file`.
- `claude --version` prints one line and starts no session. `claude --help`
  lists the flags teamwire passes to start a member; `FAKE_CLAUDE_HELP_WITHOUT=--effort`
  leaves one out. `herdr --version` prints one line.
- `claude mcp add --scope user NAME -- CMD ARGS...` and `claude mcp remove
  --scope user NAME` change the `mcpServers` map of `<dir>/.claude.json`. As
  in Claude Code, add exits 1 for a name that exists and remove exits 1 for a
  missing one. Both refuse unless `CLAUDE_CONFIG_DIR` names `<dir>`, because
  the real `claude` writes there. `FAKE_CLAUDE_MCP_FAIL=add` (or `remove`)
  makes that command exit 1.
- `claude plugin marketplace add|update|remove`, `claude plugin
  install|update|enable|disable|uninstall ID --scope user` and `claude plugin
  --help` keep `plugins/known_marketplaces.json`, `plugins/installed_plugins.json`
  and `enabledPlugins` in `settings.json` under `<dir>`. Only local directory
  marketplaces work. Install copies the plugin into `plugins/cache/` under its
  `plugin.json` version, and `update` copies again only when that version
  changed, so a test sees a stale copy unless teamwire runs `update`. Both
  refuse unless `CLAUDE_CONFIG_DIR` names `<dir>`. `FAKE_CLAUDE_PLUGIN_FAIL`
  set to a command (`install`, `marketplace add`, ...) makes it exit 1.
- The prompt `/exit` ends the session.
- It never outlives the test process that made its world. `FakeHerdrEnv`
  holds an exclusive lock on `<root>/owner.lock` for its whole life and names
  the file in `FAKE_OWNER_LOCK`. About once a second, while it waits for a
  prompt or a key and during a `never_stop` turn, the agent tries a shared
  lock on that file. When the lock is free or the file is gone, the agent
  exits as on `/exit`. The kernel frees the lock however the test process
  ends, so this works after a SIGKILL, when `FakeHerdrEnv`'s `Drop` never
  runs. Without the variable the agent never checks. A `run` step or a hook
  that is still going when the owner ends is stopped too: each runs in a
  process group of its own, and the agent ends that group.
- `FakeHerdrEnv`'s `Drop` and `pane close` end an agent and the shell step it
  is running, except when the pane's `status.json` says `exited`: the pid may
  belong to another process by then. They find the step's group in the pane's
  `step.pgid`, and a step's command starts only after the agent has written
  that file: the shell first waits for a go-ahead line on its standard input.
  An agent ended before it sent the go-ahead closes the pipe, and its shell
  exits without running the command. So an agent ended at any moment leaves
  no step running.

The script (`FAKE_CLAUDE_SCRIPT` names a JSON file; `ClaudeScript` builds it):

```json
{
  "turns": [[{"run": "teamwire send lead 'hello'"}, {"print": "some text"}, {"sleep_ms": 50},
             {"background_tasks": ["build"]}]],
  "on_hold": [{"run": "teamwire done --summary 'fixed'"}],
  "startup": "none | trust | escalated_trust",
  "fault": "none | never_stop | stop_twice | wrong_session | exit_without_stop",
  "no_hook": false,
  "final_message": "text for last_assistant_message"
}
```

`turns[n]` is what the (n+1)th prompt does; the last list repeats. A `run`
step is `sh -c <command>` with the settings `env` applied; its output and
`[exit N]` go to the screen. Faults: `never_stop` (steps run, the hook never
does, the agent stays `working`), `stop_twice` (the hook runs twice for one
turn), `wrong_session` (the hook input names another session), 
`exit_without_stop` (the process ends after the steps without the hook),
`no_hook` (a harness without a turn-end hook). `startup: trust` prints the
plain folder-trust dialog (`PLAIN_TRUST_TEXT`, "Quick safety check: Is this a
project you created or one you trust?", then "No, exit" and "Yes, I trust this
folder"); `escalated_trust` adds `ESCALATED_TRUST_TEXT`, which holds every
escalation marker ("will apply without asking", "runs commands to mint",
"headersHelper", "This folder adds", "pre-approves"; `TRUST_MARKERS` and
`TRUST_ESCALATION_MARKERS` list them). While a dialog is open the agent is
`blocked`. The cursor starts on "No, exit" (as in Claude Code): **only `down`
then `enter` trusts the folder.** `1`, `2` and other keys do nothing, and a
bare `enter` takes "No, exit", which ends the session, as do `esc` and
`ctrl+c`. An adapter must send `Down`, `Enter`, and only for the plain dialog.

A `permission` step asks permission for one call, as Claude Code 2.1.327
does (ADR 0052):

```json
{"permission": {"tool": "Bash", "input": {"command": "rmdir /usr"}, "timeout_ms": 120000}}
```

It prints the captured critical-path dialog, from its `Bash command` line to
its `Esc to cancel` line with the countdown line, and marks the agent
`blocked`. It runs each `PermissionRequest` hook command from `--settings`
with the stdin Claude Code sends (`session_id`, `transcript_path`, `cwd`,
`permission_mode: "bypassPermissions"`, `hook_event_name`, `tool_name`,
`tool_input`, `permission_suggestions: []`) and takes the first
`hookSpecificOutput.decision` a hook prints. An allow prints `Allowed by
PermissionRequest hook`; a deny prints `Denied by PermissionRequest hook`
and `Reason: <message>`. A key typed while it waits answers instead: `1` or
`enter` allows, `2`, `esc` or `ctrl+c` denies. With no answer it denies after
`timeout_ms` (default 120000) and prints `Not run · permission denied`. Each
outcome is written to `<claude dir>/permission/<session>-<n>.json` as
`{"by":"hook"|"key"|"timeout","decision":"allow"|"deny","message":<text or
null>}`, n counting the session's dialogs from 1;
`FakeHerdrEnv::permission_outcomes(session)` reads them, so a test can prove
that no key answered the dialog.

## Where the fakes still differ from the real tools

Checked against `herdr --skill`, `herdr api schema --json` (protocol 22),
read-only real calls (`agent list`, `agent get`, error and usage output of
`agent start/get/prompt/read/send-keys`), the Python launcher, and 82 real
`~/.claude/sessions/*.json` files.

herdr:

- A real pane runs the login shell environment plus `HERDR_*` variables. The
  fake starts agents with a **cleared** environment on purpose: stricter, so a
  member that relies on inherited variables fails in a test.
- The fake runs only `--kind claude` (`fake-claude`). Real herdr detects and
  starts other agent kinds too.
- `agent start` has no shell in between: the agent is started directly with
  the arguments after `--`. Real herdr types a command into the pane's shell
  and rejects arguments it cannot quote (the fake rejects only a newline).
- The names of some codes and result types are not confirmed by a real call and
  are the fake's best reading of the schema: `invalid_timeout` (the schema
  gives only the limits), `invalid_key`, `pane_not_found`, `tab_not_found`,
  `fake_misconfigured`; `workspace rename`, `tab rename` and `pane rename`
  answer `workspace_info`, `tab_info` and `pane_info`; `pane close` answers
  `ok`. The usage lines for commands other than `agent start|get|prompt` are
  written by hand.
- `agent_status` is `done` after a turn and stays `done` until the next turn.
  Real herdr turns `done` into `idle` once a client has looked at the agent.
  There is no `agent focus`, `agent wait`, `agent rename` or `agent explain`.
- `--env` on `workspace create`, `tab create` and `pane split` is not
  implemented. Real herdr has it (see the lead's note on `sets_env_at_spawn`).
- `pane split`, `worktree`, `workspace close`, `tab list`, events and the socket
  API do not exist in the fake. Tab and workspace `focused` is always false.
- `agent read` ignores `--source`, `--format` and `--strip-ansi`; the screen
  is the agent's captured output.
- `agent prompt --until` is parsed and ignored.

Claude Code:

- Session files hold the keys the real file has, but `procStart`,
  `messagingSocketPath`, `peerFeatures` and `nameSource` are absent, and the
  `shell` status is never written.
- A `background_tasks` entry is `{"id","status":"running"}`. A real Claude
  Code 2.1.284 entry also has `type` (`"shell"`), `description` and `command`:
  `{"id":"b946yuhy9","type":"shell","status":"running","description":"..","command":"sleep 900"}`.
- The transcript file contents are guesses; only the key names are known.
- `claude agents --json` reads the session files only. The real command also
  lists finished background sessions with `--all`, which the fake ignores.
- `claude plugin` is a guess from `claude plugin --help` and the files in a
  real `~/.claude/plugins/` on 2026-10-16. Nothing here ran a real `claude
  plugin install` of a local directory marketplace, so the shapes in
  `known_marketplaces.json` (`source.source` is `directory`) and the cache
  layout are not confirmed.
- `claude mcp` knows only `add` and `remove` at user scope. The entry it
  writes, `{"type":"stdio","command":..,"args":[..],"env":{}}`, matches what
  Claude Code 2.1.296 wrote on 2026-10-10.
- There is no MCP client, no PostToolUse hook run and no model: the script
  decides everything. A permission dialog appears only at a `permission`
  step, never on its own, and its screen is the captured Bash dialog for any
  tool.
