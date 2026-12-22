import { useState } from "react";
import { Icon, ListSearch } from "./Navigation.tsx";
import type { Ask } from "../shared/teamwire.ts";
import { Asks } from "./Asks.tsx";
import { Attention } from "./Attention.tsx";
import { Empty, RefChips, StateChip } from "./components.tsx";
import { attentionItems, rankAttention, teamKey } from "./model/attention.ts";
import { livenessInfo, membersByCategory, sortTeams, type TeamModel } from "./model/teams.ts";
import { href } from "./model/route.ts";
import { afkChip, freshnessText } from "./model/status.ts";

export function Overview({ teams, asks, asksProblem, actions, loaded, neverPolled }: { teams: TeamModel[]; asks: readonly Ask[]; asksProblem: string | null; actions: boolean; loaded: boolean; neverPolled: boolean }) {
  const [search, setSearch] = useState("");
  if (!loaded) return <Empty title="Waiting for the first poll…" />;
  // An empty list from a failed poll says nothing about the home.
  if (neverPolled && teams.length === 0) {
    return <Empty title="Waiting for teamwire">No poll has worked yet. The banner above says why.</Empty>;
  }
  if (teams.length === 0) {
    return <Empty title="No teams under this teamwire home">A team shows up here once its lead launches it.</Empty>;
  }
  const term = search.trim().toLowerCase();
  const matches = teams.filter((t) =>
    [t.name, t.title, ...t.members.map((m) => m.role)].some((v) => v?.toLowerCase().includes(term)),
  );
  const sorted = sortTeams(matches);
  const queue = rankAttention(attentionItems(sorted));
  const roles = new Map(sorted.flatMap((t) => (t.name === null ? [] : [[t.name, new Set(t.members.map((m) => m.role))] as const])));
  // The first row of a team in the ranked queue is its worst.
  const worst = new Map<string, string>();
  for (const i of queue) if (!worst.has(teamKey(i))) worst.set(teamKey(i), i.word);
  const n = queue.length;
  const members = sorted.reduce((sum, t) => sum + t.members.length, 0);
  return (
    <>
      <div className="page-head list-head">
        <div>
          <h1>Teams</h1>
          <p className="lede" role="status">
            {sorted.length} {sorted.length === 1 ? "team" : "teams"} · {members} {members === 1 ? "member" : "members"} · {" "}
            {n ? <button className="link-btn" onClick={() => document.getElementById("queue-h")?.focus()}>{n} {n === 1 ? "alert" : "alerts"}</button> : "No alerts"}
          </p>
        </div>
        <ListSearch label="Search teams or roles" value={search} onChange={setSearch} />
      </div>
      {/* Every open question shows whatever the search says: a team waits on each. */}
      <Asks asks={asks} problem={asksProblem} actions={actions} showTeam />
      {sorted.length === 0 ? (
        <Empty title="No matching teams">Try another team name or member role.</Empty>
      ) : (
        <div className={n ? "workspace with-alerts" : "workspace"}>
          <section aria-labelledby="teams-h">
            <h2 id="teams-h">Team directory <span className="count">{sorted.length}</span></h2>
            <ul className="teams">
              {sorted.map((t) => (
                <li key={t.key}>
                  <TeamRow team={t} flag={worst.get(teamKey({ team: t.name, teamTitle: t.title })) ?? "No alerts"} />
                </li>
              ))}
            </ul>
          </section>
          {n > 0 && <Attention items={queue} roles={roles} />}
        </div>
      )}
    </>
  );
}

/** One row: the title and facts, the member strip worst first, and the team's worst queue word. */
function TeamRow({ team, flag }: { team: TeamModel; flag: string }) {
  const s = team.status;
  const lead = livenessInfo(s.lead);
  const n = team.members.length;
  const facts = [team.name ?? "no name", `${n} ${n === 1 ? "member" : "members"}`, s.watch.state === "none" ? "no watch" : `watch ${s.watch.state}`, s.afk ? afkChip(s.afk) : null].filter((f) => f !== null);
  const body = (
    <>
      <div className="tname">
        <div className="team-heading">
          <h3>{team.title}</h3>
          <StateChip word={lead.label} category={lead.category} />
        </div>
        <p className="sub">{facts.join(" · ")}</p>
        {s.progress && (
          <p className="tnow">
            {s.progress.now} <span className="sub">({freshnessText(s.progress)})</span>
          </p>
        )}
        <RefChips refs={s.refs} />
      </div>
      <div className="strip">
        {n === 0 ? <span className="quiet">No members reported.</span> : membersByCategory(team.members).map((m) => <StateChip key={m.role} word={`${m.role} · ${m.state === "done(done)" ? "done" : m.state}`} category={m.category} title={m.state} />)}
      </div>
      <span className="tflag">{flag}{team.name && <Icon name="next" />}</span>
    </>
  );
  // A team with no name has no detail page to open.
  return team.name === null ? <div className="trow">{body}</div> : <a className="trow" href={href.team(team.name)}>{body}</a>;
}
