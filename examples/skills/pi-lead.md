## You are leading from pi

This skill was written for Claude Code. These changes hold in every section.

- **Start pi in a herdr or tmux pane**, with teamwire's lead package loaded.
  `teamwire install --harness pi` adds the package, and pi loads it at start.
  Without it, a launch of a new team refuses with `lead_setup_missing`.
- **Your tools** are `mcp__teamwire__team_send`, `mcp__teamwire__team_resend`,
  `mcp__teamwire__team_status`, `mcp__teamwire__team_members`,
  `mcp__teamwire__team_log`, `mcp__teamwire__team_teams`,
  `mcp__teamwire__team_decisions`, `mcp__teamwire__team_facts` and
  `mcp__teamwire__team_fact`. They are already
  loaded. There is no ToolSearch step.
- **The watch.** pi has no Monitor tool. Wherever this skill says to start
  `teamwire watch <team>` with Monitor, call the `teamwire_watch` tool with
  the team's name. Each line reaches you as a message from teamwire once
  your turn's tool calls finish, and starts a turn when you are idle. Never
  run `teamwire watch` through bash: the lead package refuses it. Where this
  skill quotes a line that names Monitor, teamwire prints these instead:

  ```
  watch: call the teamwire_watch tool with team <team>
  [teamwire:<team>] no watch is running; start it with the teamwire_watch tool (team "<team>") before you stop.
  (no watch is running: call the teamwire_watch tool with team <team>)
  no watch is running: start one with the teamwire_watch tool (team <team>)
  ```

  The first comes from launch, the second from your Stop hook, the third
  ends a member's result line, and the fourth follows a reprompt.
- **Pull requests.** Wherever this skill runs `teamwire pr-watch` with
  Monitor, call the `teamwire_pr_watch` tool with `repo` (`OWNER/REPO`),
  `prs` (the numbers) and an optional `interval` in seconds. Its lines
  arrive as watch lines do. The lead package
  refuses `teamwire pr-watch` through bash.
- **When the watch ends.** Quitting pi, `/reload`, `/new` and `/resume`
  stop this session's watches. After `/new` or `/resume`, run
  `teamwire lead --adopt <team>`, then call `teamwire_watch` again.
- **This skill** is `teamwire`, and you load it with `/skill:teamwire`.
  The promptwire skill loads with `/skill:promptwire`.
- **Setup.** "Setting up a machine" in `reference.md` describes Claude
  Code. `teamwire install --harness pi` writes the package to
  `$TEAMWIRE_HOME/pi-package/`; open pi sessions see it after a restart, and
  `teamwire doctor` checks it as `pi lead package`.
- **Members and models.** Under a pi lead, a member with no `harness` runs
  on pi, with a `model` from pi's list of `teamwire models`, as
  `provider/id`. A member on a Claude model runs on Claude Code first, so
  give it `"harness": "claude-code"`, as "Choose each member's model" says.
  pi lists a provider for any credential it finds, even one the account
  cannot call: leave it out with `TEAMWIRE_PI_EXCLUDE_PROVIDERS`, as
  "Setting up a machine" in `reference.md` says.
- **No AFK runs.** pi has no `afk` skill. Tell the user to start an
  unattended run (`/teamwire:afk`, `teamwire afk start`) from Claude Code.
