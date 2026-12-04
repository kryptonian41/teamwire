import { Fragment, type ReactNode } from "react";
import type { FactEntry, ListedFact } from "../shared/memory.ts";

function Fields({ rows }: { rows: [string, ReactNode][] }) {
  return <dl className="memory-fields">{rows.map(([label, value]) => value != null && value !== "" &&
    <Fragment key={label}><dt>{label}</dt><dd>{value}</dd></Fragment>)}</dl>;
}
const actor = (kind: string, role?: string | null) => role ? `${kind} · ${role}` : kind;
const code = (s: string | null | undefined) => s ? <code>{s}</code> : null;
const lines = (ss: string[] | undefined) => ss?.length ? <ul>{ss.map((s,i) => <li key={i}><code>{s}</code></li>)}</ul> : null;

/** The same stored history can be read at close or today. Only a live read
 * has a CLI assessment; never derive a status or a checked grade at close. */
export function FactDetail({ entry: e, listed }: { entry: FactEntry; listed?: ListedFact }) {
  return <article className="memory-detail" aria-label={`History of ${e.display_id}`}>
    <Fields rows={[
      ["Kind", e.kind], ["Scope", e.scope], ["Evaluated status", listed?.status], ["Grade", listed?.grade],
      ["Changed paths", lines(listed?.changed)], ["Status reason", listed?.reason],
      ["Recorded state", e.state === "proposed" ? "proposed · not accepted" : e.state],
      ["Entry ID", code(e.ulid)], ["Originating team", e.team_name], ["Team ID", code(e.team_ulid)],
      ["Writer’s repository", code(e.repo_root)], ["Repository key", code(e.repo_key)],
      ["Ticket refs", e.refs.map(r=>`${r.provider}:${r.id}`).join(", ")],
      ["Created", e.created_at], ["Updated", e.updated_at], ["Retirement / rejection reason", e.retired_reason],
      ["Replaced by", code(e.replaced_by)], ["Purged by", e.purge && actor(e.purge.by_kind,e.purge.by_role)],
      ["Purged at", e.purge?.at], ["Purge reason", e.purge?.reason],
    ]}/>
    <h3>Revisions ({e.revisions.length})</h3>
    {e.revisions.toReversed().map(r => <section className="memory-revision" key={r.n}>
      <h4>Revision {r.n}</h4>
      <p>{r.text || "(No stored text)"}</p>
      <Fields rows={[
        ["Written",r.written_at], ["Author",actor(r.author_kind,r.author_role)], ["Author team ID",code(r.author_team_ulid)], ["Generation",r.author_generation],
        ["Written grade",r.grade], ["Command",code(r.evidence.command)], ["Exit code",r.evidence.exit_code], ["Output",code(r.evidence.output)],
        ["Commit",code(r.evidence.commit)], ["Citations",lines(r.evidence.cites)], ["Reported source",r.evidence.source],
        ["Decided by",r.evidence.decided_by], ["Decided on",r.evidence.decided_on],
        ["Anchors",lines(r.anchors.map(a=>`${a.path} · blob ${a.blob} at ${a.commit}`))], ["Recheck (text only)",code(r.recheck)],
      ]}/>
    </section>)}
    <h3>Checks ({e.checks.length})</h3>
    {!e.checks.length && <p className="quiet">No recorded checks.</p>}
    {e.checks.toReversed().map(c => <section className="memory-revision" key={c.ulid}>
      <h4>{c.exit_code === 0 ? "Passed" : "Failed"} · revision {c.n}</h4>
      <Fields rows={[
        ["Checked",c.at], ["Run by",actor(c.run_by_kind,c.run_by_role)], ["Runner team ID",code(c.run_by_team_ulid)],
        ["Exit code",c.exit_code], ["Duration",`${c.seconds} s`], ["Output",code(c.output)], ["Commit",code(c.commit_sha)],
        ["Checked blobs",lines(Object.entries(c.anchor_blobs).map(([path,blob])=>`${path} · ${blob || "(missing)"}`))],
      ]}/>
    </section>)}
  </article>;
}
