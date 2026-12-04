# ADR 0065: A closed team comes back with `teamwire reopen --restore`

Status: accepted, 2026-12-01. Extends reopen, and ADR 0002 decision 7 on the
archive. ADR 0015 stands: restore only reads an archive. ADR 0063 stands,
with one addition: a restore makes the facts that the team's close retired
active again. Schema version 14.

## Context

On 2026-11-30 the lead of team `authsev` ran `teamwire close authsev`. A
human review then came back with findings for the same implementers.
`teamwire reopen authsev --role <role>` could not bring any of them back.
The lead launched a new team on the same branches, and every member lost its
session context.

Reopen failed at three points after a full close:

1. Close's last step, `delete_state`, deletes `teams/<team>/`, `team.db`
   with it. Reopen's first read opens that database, so it exited 1 with
   `no database`. The hint named the archive only as the literal
   `$TEAMWIRE_HOME/archive/`, and gave no next step.
2. With the state folder back (after `close --keep-state`, or copied from
   the archive), reopen refused any team whose state was not `open`. No
   store method moved a team from `closed` back to `open`.
3. Close removed every worktree folder, so reopen would refuse each
   worktree member with "its working directory ... is gone".

No ADR decided that close is final. Two separate choices made it final by
accident. ADR 0002 and INV-31 delete the state folder after the archive is
verified, because the archive must be the one complete copy. The first
reopen commit (3d4dd270) refused any team that was not `open`, and gave no
reason. The skill text said reopen brings back "a team whose sessions were
closed", which the `authsev` lead read as covering `teamwire close`.

The archive holds what a restore needs. It holds `team.db`, every regular
file of the team folder, and `SHA256SUMS`. The per-run files are among them,
with each member's token, and their tokens match the hashes in the store.
The member branches stay in the repository, because close never deletes a
branch. The members' saved sessions stay in each harness's own folder, until
the harness deletes them.

## Decision

Apoorv chose this design on 2026-12-01 (option 1 of the options document
in team `reopenarc`).

1. **The flag is opt-in.** `teamwire reopen <team> --restore` brings a
   closed team back. Plain `teamwire reopen <team>` on a closed team still
   refuses with exit 1, before it opens the store. The refusal says the team
   was closed, names the real path of its newest archive, and gives the full
   command, with `--role R` when one was given. After `close --keep-state`
   it also names the kept state folder. `--dry-run` refuses the same way.
   The generic `NO_DATABASE_HINT` text stays for `status` and the MCP
   server.

2. **The source.** Restore takes the first of these that applies:
   - the state folder `teams/<team>` that `close --keep-state` left, used in
     place with no archive check and no copy;
   - `--archive DIR`, a plain folder name under `$TEAMWIRE_HOME/archive/`,
     with the rule of `teamwire events --archive`, through the same check,
     `places::archive_name_ok`;
   - the newest archive of the team by its folder name: the day, then the
     time with a bare day first, then the number.

   The newest archive is picked by name, not by `places::newest_archive`,
   which skips an archive whose `team.db` cannot be read. A damaged newest
   archive is refused, and names the damaged file. Falling back to an older
   archive would bring back an older run without saying so.
   `--archive` beside a kept folder is refused, and the refusal names both.
   A kept folder is refused when it, or anything in it, is a symbolic link,
   or when its `team.db` names another team: a closed team `beta` renamed to
   `teams/alpha` never opens under alpha's name.

   A restore killed after its copy became `teams/<team>` and before its
   store write leaves a closed folder that looks like a kept one. Just
   before that rename, restore writes the note
   `$TEAMWIRE_HOME/restoring/<team>.source`: the archive, the hash of its
   `SHA256SUMS`, and the copy's team ulid and newest event `seq`. A closed
   folder whose ulid and newest `seq` match the note is that copy, and
   restore finishes it as the archive restore it was. `--archive` naming
   another archive is refused, naming both. The store write that opens the
   team removes the note. A note the folder no longer matches leaves the
   folder as kept state.
   A `teams/<team>` that holds a team that is not closed is refused, such as
   a new team that took the name. Restore brings a team back only under its
   own name and into its own `$TEAMWIRE_HOME`. The per-run files name
   absolute paths under `$TEAMWIRE_HOME/teams/<team>/`, so the copy keeps
   them unchanged and issues no new token.

3. **The caller becomes the lead.** Before it copies anything, restore
   refuses a caller that is not an interactive session of the harness that
   the team's lead ran on. `Tx::adopt_lead_in` changes the lead's session id
   and kind, never its harness or host. The caller is recorded as the lead
   in restore's own store write. Restore never resumes the old lead, whose
   session is dead in the normal case. This holds with and without `--role`.
   The caller check lives in `teamwire-launch`, because launch may not
   depend on `teamwire-msg`. A `--role R` the team never had is refused
   before anything changes too: once the store write opened the team,
   `--restore` cannot run again.

4. **The archive is checked, and only read.** Restore hashes every file
   against `SHA256SUMS` and refuses a missing, extra or changed file, naming
   it. The list must name `team.db`: the hash loop checks only the files the
   list names, and `integrity_check` passes any whole database. The archived
   `team.db` must be a regular file and pass `integrity_check`. Restore also
   refuses a `team.db-wal`, `-shm` or `-journal` at the archive's root, and
   a symbolic link anywhere, whose target could be outside the team's own
   files. Close keeps its check as it was apart from the `team.db` line,
   because close may hold the archived database open while it checks.
   Restore checks an archive before it first reads the archived database. This part of
   close's check needs only the archive, so it moved into `teamwire-store`
   (`check_archive`, `check_archive_files`, `check_archive_db`), and close
   calls it from there. Close keeps its comparison with the live folder and
   the live team row. Restore never writes into an archive (ADR 0015). It
   reads archives only from `$TEAMWIRE_HOME/archive/`, which is how it
   keeps to its own home.

5. **The copy.** Restore builds the copy in
   `$TEAMWIRE_HOME/restoring/<team>-<pid>`, outside `teams/`, so no command
   lists a half-built copy as a team. It copies `team.db` through SQLite's
   backup API, keeps each file's mode (the per-run files are 0600), and
   makes each folder 0700. It leaves out close's own files at the archive's
   root: `SHA256SUMS`, and the leftovers `SHA256SUMS.next` and
   `team.db.new`. A copied `SHA256SUMS` would make the next close fail its
   own check. The archive's check returns the hash each listed file had,
   and the copy compares each file's bytes with it before it writes them.
   `team.db`, which the backup API reads on its own, is hashed again after
   the backup. A file changed, added or gone after the check stops the copy,
   so restore never copies bytes it did not check. The finished copy is
   renamed to `teams/<team>`. The next restore removes a leftover staging
   folder first, as close removes its `.partial-` folders.

6. **The open is one write.** `Tx::restore_team` moves the team from
   `closed` to `open`, records `team.restored`, and records the caller as
   the lead through `adopt_lead_in`. The event's data names the source: the
   archive's path and the SHA-256 of its `SHA256SUMS` file, or
   `kept_state`. The close lock is clear afterwards, so a later close runs
   every step and takes a new archive under the existing naming rule.
   Restore then starts the sleep hold through `ensure_hold`, before any
   member's setup or resume, because the caller already leads.

7. **The facts come back.** The lead decided on 2026-12-01 that a restore
   makes the team's facts active again. Close retired the team's active
   `team` entries in `facts.db`. Restore moves back an entry of `team` scope
   and this team's ulid, retired with the exact reason `team closed`, not
   replaced by another entry, retired at or after the newest `team.closing`
   event of the restored store, and `active` before that retire. Close
   retires only active entries, so an earlier retire, or the retire of a
   proposal, was a person's, and stays. The fact store's history gives the
   state before the retire: `entry.added` and every state move record the
   state they leave the entry in. Each entry gets an `entry.accepted` event
   with `from: retired` in its data, so `facts.db` needs no schema step. A
   fact store that is missing or fails gives a warning and never stops the
   restore. A missing `facts.db` is named as missing, rather than read as a
   store where close retired nothing.

   A facts step that failed, or a restore killed between its store write and
   the facts write, must not leave the facts retired for good, because
   `--restore` refuses the open team. So every plain reopen of a team whose
   newest lifecycle event (a close, a restore or an open) is `team.restored`
   runs the step again. A second run changes nothing, so running it on each
   such reopen is safe.

8. **The members come back through reopen's member step.** It runs for every
   dead member, or for `--role R` alone. The step belongs to reopen itself,
   so plain reopen on an open team also uses it. For each member, in order:
   1. The session check (decision 9). A member whose session is gone is
      refused before any worktree is added.
   2. The branch rules (decision 10).
   3. The worktree, added at the member's recorded path on its recorded
      branch, with `TASK.md` from `briefs/<role>.md` and the `/TASK.md`
      line in `info/exclude`. Launch's helpers do each part. After the add,
      reopen compares the new worktree's commit with the tip the branch
      rules checked, because git adds a branch by its name. A branch that
      moved while reopen waited for the worktree lock takes the worktree
      back and refuses the member.
   4. The scratch folder, made again and empty when it is gone. A folder
      that a `--keep-state` close left stays as it is.
   5. The setup command (decision 11).
   6. The resume by the session's id, with the member's per-run files, as
      reopen resumes a member today.

   A folder at the member's recorded path counts as its worktree only when
   no close removed the worktree since the member's newest `member.started`
   or `member.worktree_readded`. `ReadTx::worktree_removed_by_close` tells.
   After such a close, the folder belongs to someone else, such as a new
   team's checkout on the same branch, or is what a re-add whose setup
   failed left. Reopen then adds the worktree back, and the folder refuses
   the member as a taken path. On an open team, a folder deleted by hand is
   added back too. git still lists it as prunable, and reopen prunes that
   record under the worktree lock before the add.

   A refused member never stops the others. Each member gets its own line,
   and reopen exits 2 when some member was refused or failed.

9. **Sessions.** `Harness::session_saved` reports whether a member's saved
   session can still be resumed: `Some(true)`, `Some(false)`, or `None`
   when the harness cannot tell. The default is `None`. Claude Code finds
   `<id>.jsonl` in any project folder under its Claude directory, as its own
   resume lookup does, through the lookup behind `fill::find_transcript`.
   pi finds `<time>_<id>.jsonl` through `session::session_file`, in the folder that
   teamwire passes with `--session-dir`. Reopen refuses a member whose
   session is gone, with a hint to add a new member with
   `teamwire launch --add`. `None` resumes with a warning. Without this
   check, Claude fails later with `No conversation found`, and pi may start
   an empty session under the old id with no error. Only members are
   checked. The fake `claude` now writes its transcript where the real one
   does, `<claude_dir>/projects/<project folder>/<id>.jsonl`.

10. **Branch rules.** Close records each worktree member's branch tip in the
    data of its `remove_worktrees` step, as `tips`, and the rescue branch it
    made, as `rescues`. `archive_final` runs after `remove_worktrees`, so the
    archived store holds both. For a worktree whose folder is already gone,
    close records the tip only when no earlier close recorded one for the
    member. A member a restore did not add back keeps the earlier record,
    which is where its own work ended. The tip that counts is close's
    newest record. With none, reopen uses the member's newest
    `verify_records.head_sha`. Every branch message names which of the two
    it used. With neither, the branch counts as moved.
    - A branch at its recorded tip is added back as it is.
    - A branch with commits after the recorded tip is refused unless
      `--accept-moved` is given. The refusal lists the commits as
      `git log --oneline` lines, at most 10, then a count. A rewritten
      branch, whose tip does not descend from the recorded tip, is refused
      the same way, listing the commits on its tip that the recorded tip
      lacks. `--accept-moved` warns that `teamwire verify` will count those
      commits as the member's own. `member.worktree_readded` records
      `moved`, true only when such a branch was let through, beside
      `accepted_moved`, which records that the flag was given.
    - A deleted branch refuses the member.
    - A rescue branch refuses the member, because its newest work is only
      on that branch. The refusal names the branch and `teamwire launch
      --add`.
    - A taken path, or a branch checked out elsewhere, refuses the member
      with launch's reasons.
    - A branch that tracks `TASK.md`, or a repository whose `.worktrees/`
      git does not ignore, refuses the member with launch's reasons, checked
      at the branch's tip. Launch and reopen call the same helpers.

11. **Setup.** Launch records the member's setup command in its
    `member.creating` event under `setup`: the command, or `""` for none. A
    re-added worktree runs that command, the same way launch runs it. A
    store from an older build has no key. `--setup CMD` then supplies the
    command for every worktree that reopen adds back in that run, and
    without it reopen warns that the checkout has no dependencies installed.
    A recorded `""` runs nothing and warns nothing. A setup that exits
    non-zero refuses the member and removes its worktree, as launch does.
    When the setup made files, git keeps the worktree (see Known limits).
    Reopen records `member.worktree_readded` with the `info/exclude` lines
    the re-add added, and close reads that event beside `member.started`,
    so the next close takes those lines back. Close counts only the events
    after the newest `remove_worktrees` step that ended `ok`. A line an
    earlier close took back, which the user then added again by hand, stays.

12. **The dry run and running it again.** `--restore --dry-run` prints the
    caller check, the source and its check, the new lead, the facts it would
    make active, and per member its session, its branch and what restore
    would do. Every member gets its session line, a pane member too. A
    re-add with no recorded setup gets its warning in the dry run, while
    `--setup` can still be given. It plans the members from the archive's
    `team.db`, opened
    read-only, or from the kept folder. It writes nothing anywhere: no
    staging folder, no state folder, no worktree and no row. A restore that
    stops before its store write leaves the team closed, and running
    `--restore` again finishes the job. One that stops after the write
    leaves the team open, and plain reopen brings back the remaining
    members. `--restore` on an open team refuses and names that plain
    reopen command.

13. **Two commands at once.** Restore takes the per-team restore lock
    `$TEAMWIRE_HOME/restoring/<team>.lock` before its first write, and
    holds it through the store write. Under the lock it looks at the
    team's state again, and refuses when another restore or a close changed
    it. So a second restore of the same team can no longer delete the first
    one's staging folder. Close's delete step holds the same lock around its
    last archive check and the rename out of `teams/`, so it never deletes a
    folder that a restore just opened in place. A busy lock refuses after 5
    seconds. The lead asked for an exclusive create, as launch and close
    take their locks. The lock is `Platform::lock_file` instead, the
    advisory lock that the worktree and exclude locks use: a killed holder
    holds nothing, so no stale lock file needs a clear step. The store owns
    the paths (`restore_lock_path`, `restoring_dir`).

## The store

Schema version 14 (`crates/teamwire-store/src/schema/v14.sql`) rebuilds
`events` with two more types in its CHECK list: `team.restored` and
`member.worktree_readded`. It adds no table and no column, and keeps every
row, every `seq` and the AUTOINCREMENT counter, as version 12 did. A store at
version 14 makes an older `teamwire` refuse the team with exit 6. A restore
migrates an archived store of an older version when it opens the copy; the
archive itself stays at its version.

## Rejected

- **Close stops deleting the state folder.** That changes close for every
  team to serve the rare one that comes back, and the archive already holds
  the state. Whether close should keep the state is left open.
- **Plain reopen restores without a flag.** A closed team then comes back
  by accident, with its old lead's rights given to whoever ran reopen.
- **Resume the old lead.** Its session is dead in the normal case, and the
  person who runs the restore is the one who leads now.
- **Restore under a new name or into another home.** The per-run files
  name absolute paths under the old team folder, and their tokens match the
  stored hashes. Both would need rewriting, and a new token for every
  member.
- **Mark the archive as used.** The archive stays read-only (ADR 0015). A
  later close takes a new archive.
- **Re-add a worktree detached at a rescue branch.** Rescue branches are
  rare. A new member on the rescue branch keeps the rules simple.
- **A new fact event type for a restored entry.** A new type needs a schema
  step in `facts.db`, which is shared by every team on the machine. Every
  older `teamwire` would then refuse that file.
- **The caller check in `teamwire-msg/src/lead.rs`.** Launch may not depend
  on `teamwire-msg`. The check needs only `Harness::caller_session`.

## Known limits

- **Claude Code deletes transcripts** after `cleanupPeriodDays`, 30 days by
  default. A member whose transcript is gone is refused, and needs a new
  member.
- **Scratch folders are not restored**, and neither is the closer's clone,
  because the archive holds neither. A re-added member gets an empty
  scratch folder.
- **A lead on another harness cannot restore the team.** A pi session
  cannot restore a team that a Claude Code lead ran, and the reverse.
- **An archive written with `--archive-to` is out of reach.** Restore reads
  only `$TEAMWIRE_HOME/archive/`. Move the archive there first.
- **A rescue branch needs a new member** with `teamwire launch --add`.
- **pi may start an empty session when run from another folder.** Reopen
  resumes a pi member in its recorded folder, so this needs a resume by hand.
- **A fact a person retired with the reason `team closed`** after the close
  began, while it was active, cannot be told from close's own retire, and
  comes back too. A proposal retired that way stays retired.
- **A setup that fails after it made files leaves its worktree.** Reopen
  removes the worktree with `git worktree remove` and no force, as launch's
  undo does, and git refuses to remove a folder that holds untracked files.
  The folder and git's record of it stay. The next reopen does not use that
  folder: it refuses the member as a taken path, and the refusal tells the
  person to save or delete what the folder holds and run
  `git worktree remove`. A person must clean it up before the member can
  come back.
- **A worktree deleted by hand after a restore added it back** keeps the
  earlier close's tip as its record, because the next close finds no folder.
  The member's own commits since the re-add then count as moved at the next
  restore, and the lead passes `--accept-moved`.
- **A plain reopen during a restore's member step** is not kept apart from
  it. The restore lock covers the copy and the open only. A plain reopen of
  the same team in that window can resume a member that the restore resumes
  too, as two plain reopens at once can.

## Consequences

- A closed team's members come back with their sessions, branches and
  results, instead of a new team that starts from nothing.
- `teamwire metrics`, the dashboard's timeline and the OpenTelemetry export
  know the two new event types. Neither records a metric or ends a span.
- After `--accept-moved`, `teamwire verify` counts the commits made after
  the close as the member's own.
- A restored team closes again in full. Its second close takes a second
  archive, and takes back the `info/exclude` lines the re-add added.
