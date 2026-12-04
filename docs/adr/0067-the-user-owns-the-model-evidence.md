# ADR 0067: The user owns the model evidence

Status: accepted, 2026-12-04. Supersedes one part of ADR 0033: there,
`teamwire models --for <class>` read the public evidence only from
`examples/models/evidence.json`, compiled into the binary. ADR 0033's other
decisions still hold: the lead picks the model, the command shows the
ranked evidence and its sources, and it never names one best model.

## Context

`teamwire models --for <class>` shows a lead what public benchmarks and user
reports say about each model on one task class. Until this ADR the only copy
of that evidence was `examples/models/evidence.json`, compiled into the
binary. A user could refresh it only by changing teamwire's repository and
building a new binary. The refresh team of 2026-12-03 (`evref`) did that
work inside the repository.

The user wants their own copy, kept where they choose, refreshed by their
own teams, and still able to take teamwire's newer copy when it ships.

## Decision

The user made these decisions on 2026-12-04 (fact sheet f042 to f047):

1. **The user's copy wins.** `$TEAMWIRE_HOME/evidence/evidence.json`, when
   it exists, wins over the compiled-in copy. The compiled-in copy stays as
   the fallback when the user has no copy. `models --for` names the copy it
   read in its first evidence line (`your copy at <path>` or `built in`),
   and its `--json` gains `evidence.source` and `evidence.path`. A user copy
   that does not parse, or breaks a rule, is an error naming the file and
   its first five problems. It never falls back to the compiled-in copy
   without saying so, because the user would then read evidence they did
   not choose.
2. **Install pulls by default.** `teamwire install` fetches upstream's
   newest `evidence.json`, by default from
   `https://raw.githubusercontent.com/kryptonian41/teamwire/main/examples/models/evidence.json`.
   `TEAMWIRE_EVIDENCE_URL`, from the environment and then from
   `$TEAMWIRE_HOME/config.toml`, sets another URL, the way
   `TEAMWIRE_PI_EXCLUDE_PROVIDERS` is read. If the fetch fails, install
   writes the compiled-in copy and says so. `teamwire evidence pull` never
   writes the compiled-in copy.
3. **An existing copy is shown and kept by default.** Install and
   `teamwire evidence pull` print both copies (each one's `as_of` and entry
   count, the user file's modified time, its last commit in a git folder)
   and which is newer by how many days. Then they ask
   `Replace yours with teamwire's? [y/N]`. Keep is the default. With no
   terminal nothing is replaced, and the command prints the command that
   replaces, such as `teamwire evidence pull --replace`.
4. **Every replace is backed up first.** The whole evidence folder, `.git`
   included, is zipped with the system `zip` program, through
   `Platform::run`, to
   `$TEAMWIRE_HOME/evidence-backups/evidence-<YYYYMMDDTHHMMSSZ>.zip`. The
   time is the `Clock`'s, in UTC. The zip's path is printed before anything
   is written. If `zip` is missing or fails, the replace is refused and
   nothing changes.
6. **Fetching goes through `Platform`.** `Platform::fetch` GETs an `https`
   URL with `ureq` in `teamwire-platform`, which already compiles `ureq`
   for `teamwire-otel`. The user approved the resulting edge in `Cargo.lock`;
   no new package is added. The method's default refuses, so every existing
   `Platform` still compiles. It also reads `file://` URLs, for a local
   mirror and for tests, and refuses every other scheme.

These follow from them:

- The rules `crates/teamwire-core/tests/evidence.rs` asserted on the shipped
  file are now one library function, `teamwire_core::check_evidence`
  (`docs/api/core.md` section 6d). The shipped file, the user's copy and an
  upstream copy are all judged by it. An upstream copy that breaks a rule
  is refused like a failed fetch.
- `teamwire evidence check [FILE]` and `teamwire evidence status` read only.
  `status` says whether the folder is a git repository. It counts as one
  only when it is the top of its own repository, so a `$TEAMWIRE_HOME`
  inside a dotfiles checkout does not make the evidence folder one.
- In a git folder, a pull commits `evidence.json` alone, with the message
  `evidence: pull upstream as of <as_of>`. Anything else the user staged
  stays out of that commit.
- A new folder holds `evidence.json`, `notes/`, an `AGENTS.md` with the
  evidence rules for agents that edit the folder, and a `CLAUDE.md` that
  points at it. A git folder also gets `.gitignore` with `.worktrees/`.
  Install asks whether to keep the folder as a git repository (decision 5
  of the plan, built with install); `pull` asks the same with a terminal and
  takes `--git yes|no` without one.

## Alternatives considered

- **Only the compiled-in copy, refreshed by a release.** That is the old
  behaviour. A user's own refresh would then need a fork of teamwire.
- **Fall back to the compiled-in copy when the user's copy is broken.** The
  user would see evidence that differs from their own file and might not
  notice. A loud error names the file and the problems to fix.
- **Download with `curl` through `Platform::run`.** It avoids a new crate
  edge, but `ureq` is already compiled for OTLP export, gives one timeout for
  the whole call and a body limit, and needs no program on `PATH`.
- **Replace without a backup in a git folder.** A git folder can roll back,
  but a folder that is not one cannot, and one rule for both is easier to
  trust. The zip also keeps uncommitted work in a git folder.

## Out of scope

- Whether the compiled-in copy should ever be removed. That question is
  open.
- Which models count as reachable, and the content of the evidence itself.

## Consequences

- `teamwire models --for` reads `$TEAMWIRE_HOME/evidence/evidence.json`
  when it exists. A test that runs the binary in a `TestHome` with a user
  copy shows the user's entries and the source line.
- `examples/models/evidence.json` is still compiled in, once, in
  `crates/teamwire-cli/src/cmd/evidence/store.rs`, and is still the upstream
  copy a pull fetches.
- `teamwire evidence pull` writes under `$TEAMWIRE_HOME/evidence/` and
  `$TEAMWIRE_HOME/evidence-backups/`, and runs `git` and `zip` there. No
  test reaches the network: tests point `TEAMWIRE_EVIDENCE_URL` at a
  `file://` fixture.
