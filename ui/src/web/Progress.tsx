// The lead's progress updates (teamwire ADR 0072): where the work stands, and
// the older updates for what happened before. The lead's texts are plain text.

import type { ProgressUpdate } from "../shared/teamwire.ts";
import { ErrorNote, Loading } from "./components.tsx";
import { useClient, useLoad } from "./hooks.ts";
import { clockText, freshnessText } from "./model/status.ts";

export function Progress({ team, newest }: { team: string; newest: ProgressUpdate | null }) {
  if (newest === null) return null;
  return (
    <section className="progress" aria-labelledby="progress-h">
      <h2 id="progress-h">
        Where things stand <span className="sub">{freshnessText(newest)}</span>
      </h2>
      <div className="progress-box">
        <Fields update={newest} />
        <Earlier team={team} newest={newest} />
      </div>
    </section>
  );
}

function Fields({ update: u }: { update: ProgressUpdate }) {
  return (
    <dl>
      <dt>Goal</dt>
      <dd>{u.goal}</dd>
      <dt>Now</dt>
      <dd className="progress-now">{u.now}</dd>
      <dt>Changed</dt>
      <dd>{u.changed}</dd>
      <dt>Next</dt>
      <dd>{u.next}</dd>
    </dl>
  );
}

/** Read again only when the lead saves a new update: an old one never changes. */
function Earlier({ team, newest }: { team: string; newest: ProgressUpdate }) {
  const client = useClient();
  const all = useLoad(() => client.teamProgress(team), team, newest.ulid);
  if (all.error) return <ErrorNote>Earlier updates: {all.error}</ErrorNote>;
  if (!all.data) return <Loading what="earlier updates" />;
  return <EarlierList updates={all.data.progress.filter((u) => u.ulid !== newest.ulid)} />;
}

/** A closed team's updates, on its archive page. An archive from before teamwire kept them has none. */
export function ArchiveProgress({ dir }: { dir: string }) {
  const client = useClient();
  const all = useLoad(() => client.archiveProgress(dir), dir);
  if (all.error) return <ErrorNote>Progress updates: {all.error}</ErrorNote>;
  return all.data ? <ArchiveUpdates updates={all.data.progress} /> : null;
}

export function ArchiveUpdates({ updates }: { updates: readonly ProgressUpdate[] }) {
  const [last, ...earlier] = updates;
  if (!last) return null;
  return (
    <section className="progress" aria-labelledby="progress-h">
      <h2 id="progress-h">Where things stood at the end</h2>
      <div className="progress-box">
        <Fields update={last} />
        <EarlierList updates={earlier} />
      </div>
    </section>
  );
}

export function EarlierList({ updates }: { updates: readonly ProgressUpdate[] }) {
  if (updates.length === 0) return null;
  return (
    <details>
      <summary>Earlier updates ({updates.length})</summary>
      <ol>
        {updates.map((u) => (
          <li key={u.ulid}>
            <time dateTime={u.saved_at} title={new Date(u.saved_at).toLocaleString()}>
              {new Date(u.saved_at).toLocaleDateString("en-GB", { day: "numeric", month: "short" })} {clockText(u.saved_at)}
            </time>
            <Fields update={u} />
          </li>
        ))}
      </ol>
    </details>
  );
}
