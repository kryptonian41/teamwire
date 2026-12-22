# Examples

Files for you to copy by hand, except the skills and the lead's MCP server,
which `teamwire install` puts into the teamwire plugin (ADR 0018).
No command writes under `~/.claude/`. `teamwire install` only deletes the
skill file that an old build (ADR 0012) put in `~/.claude/skills/teamwire/`,
and its MCP entry in `~/.claude.json`.

| Path | What it is | Where it goes |
| --- | --- | --- |
| `presets/*.json` | The seven team shapes and the five steps added to a team (`plan-review` or `plan-review-set` first, `review-set` after the last implementer it reads, then `integrator` and `closer` after the last wave). `teamwire preset` prints them. | Copy one, fill in the `CHANGEME` and `/abs/path` values, leave out each member that has a `_launch` or `_launch_after` note and add it later with `--add`, then `teamwire launch --spec FILE`. |
| `skills/teamwire/SKILL.md` | The lead's procedures, written for `teamwire` commands and MCP tools. | Run `teamwire install`. It puts the skill, compiled into the binary from this file, into the teamwire plugin under `$TEAMWIRE_HOME/claude-plugin/`. Claude Code names it `teamwire:teamwire`. |
| `skills/teamwire/reference.md` | The lead's lookup tables: watch lines, flags, refusals, spec fields, close steps, the fact sheet. `SKILL.md` names the section to read at each trigger. | `teamwire install` puts it beside `SKILL.md`, in the Claude Code plugin and in the pi package. |
| `skills/teamwire/recovery.md` | A member in trouble or at a permission dialog, member and lead handoffs, and reopen. | The same as `reference.md`. |
| `skills/teamwire/sets.md` | Sets of readers on several model families. | The same as `reference.md`. |
| `skills/teamwire/speckit.md` | A feature built with GitHub's spec-kit. | The same as `reference.md`. |
| `skills/afk/SKILL.md` | The procedure for an unattended AFK run. | `teamwire install` puts it in the Claude Code plugin. Claude Code names it `teamwire:afk`. |
| `skills/evidence-refresh/SKILL.md` | Keeping the user's model evidence current: check, pull, refresh with a team, apply. A lead that only picks models does not need it. | `teamwire install` puts it in the Claude Code plugin, which names it `teamwire:evidence-refresh`, and in the pi package under the name `teamwire-evidence-refresh`. |
| `skills/manager/SKILL.md` | The procedure for one session that manages the leads of several teams: collect status, bring the user the decisions, pass the answers back. | `teamwire install` puts it in the Claude Code plugin, which names it `teamwire:manager`, and in the pi package under the name `teamwire-manager`. |
| `skills/pi-lead.md` | The changes a pi lead makes when it reads `SKILL.md`. | `teamwire install --harness pi` puts it into the pi package's `SKILL.md`. |
| `mcp/lead.json` | Registers `teamwire mcp --lead`, the MCP server the lead uses. | `teamwire install` carries this server in the teamwire plugin. Claude Code names its tools `mcp__plugin_teamwire_teamwire__<tool>`. A `teamwire` entry in a project's `.mcp.json` starts a second server beside the plugin's, so do not merge this file into one; `teamwire doctor` warns when it finds such an entry. |
| `mcp/facts.json` | Registers `teamwire mcp --facts`, a server with only the `team_facts` and `team_fact` tools, for the user or an outside tool with no team (ADR 0063). | The server is named `teamwire-facts`, so it never replaces a `teamwire` entry. Its caller is the user; a session that carries a member's variables is refused. A call names its repository with `repo`, else the server's working directory is used. |

The setup steps, and how to undo them, are in `docs/ARCHITECTURE.md`, section
"Installing teamwire".
