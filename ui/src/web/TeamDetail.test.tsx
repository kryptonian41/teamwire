import { expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import { mockClient, mockSnapshot } from "./api.ts";
import { ClientContext } from "./hooks.ts";
import { joinAll } from "./model/teams.ts";
import { TeamDetail } from "./TeamDetail.tsx";

function overview(actions: boolean, closed = false) {
  const snapshot = { ...mockSnapshot(0), actions };
  const team = joinAll(snapshot.status, snapshot.teams).find((t) => t.name === "docs")!;
  if (closed) team.status = { ...team.status, state: "closed" };
  return renderToStaticMarkup(
    <ClientContext.Provider value={mockClient}>
      <TeamDetail team={team} tab="overview" member={null} snapshot={snapshot} />
    </ClientContext.Provider>,
  );
}

test("pane buttons require actions and distinguish finished sessions from members that never started", () => {
  expect(overview(false)).not.toContain("Jump to ");
  const html = overview(true);
  expect(html).toContain('aria-label="Jump to lead’s pane">');
  expect(html).toContain('aria-label="Jump to auth’s pane">');
  expect(html).toContain('aria-label="Jump to closer’s pane" disabled');
  expect(html).toContain('aria-label="Jump to extra’s pane" disabled');
  const closed = overview(true, true);
  expect(closed).toContain('aria-label="Jump to lead’s pane" disabled');
  expect(closed).toContain('aria-label="Jump to auth’s pane" disabled');
});
