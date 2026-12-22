import { expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import { mockClient, mockSnapshot } from "./api.ts";
import { ClientContext } from "./hooks.ts";
import { joinAll } from "./model/teams.ts";
import { ArchiveUpdates, EarlierList, Progress } from "./Progress.tsx";
import { TeamDetail } from "./TeamDetail.tsx";

const newest = mockSnapshot(0).status.find((t) => t.team === "payments")!.progress!;
const inClient = (node: React.ReactNode) => renderToStaticMarkup(<ClientContext.Provider value={mockClient}>{node}</ClientContext.Provider>);

test("the newest update shows its four texts and how far behind it may be", () => {
  const html = inClient(<Progress team="payments" newest={newest} />);
  for (const text of [newest.goal, newest.now, newest.changed, newest.next]) expect(html).toContain(text);
  expect(html).toContain("saved 40 min ago, 2 results since");
  expect(inClient(<Progress team="payments" newest={null} />)).toBe("");
});

test("earlier updates list every one but the newest, and none means no list", async () => {
  const all = (await mockClient.teamProgress("payments")).progress;
  expect(all[0]!.ulid).toBe(newest.ulid);
  const html = renderToStaticMarkup(<EarlierList updates={all.slice(1)} />);
  expect(html).toContain(`Earlier updates (${all.length - 1})`);
  expect(html).toContain(all[1]!.now);
  expect(renderToStaticMarkup(<EarlierList updates={[]} />)).toBe("");
});

test("a closed team shows its last update and the ones before it", async () => {
  const all = (await mockClient.archiveProgress("ads-2026-10-07")).progress;
  const html = renderToStaticMarkup(<ArchiveUpdates updates={all} />);
  expect(html).toContain("Where things stood at the end");
  for (const u of all) expect(html).toContain(u.now);
  expect(renderToStaticMarkup(<ArchiveUpdates updates={[]} />)).toBe("");
});

test("the team page puts the update and the open questions above the members", () => {
  const snapshot = mockSnapshot(0);
  const team = joinAll(snapshot.status, snapshot.teams).find((t) => t.name === "payments")!;
  const html = inClient(<TeamDetail team={team} tab="overview" member={null} snapshot={snapshot} />);
  const at = ["Where things stand", "Questions for you", "<h2>Members"].map((t) => html.indexOf(t));
  expect(at.every((i) => i > 0)).toBe(true);
  expect(at).toEqual([...at].sort((a, b) => a - b));
});
