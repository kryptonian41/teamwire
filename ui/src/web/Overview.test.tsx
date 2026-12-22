import { expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import { mockSnapshot } from "./api.ts";
import { joinAll } from "./model/teams.ts";
import { Overview } from "./Overview.tsx";

test("each team heading shows the lead's own status even before members start", () => {
  const snapshot = mockSnapshot(0);
  const teams = joinAll(snapshot.status, snapshot.teams).slice(0, 2);
  for (const team of teams) team.members = [];
  const render = () => renderToStaticMarkup(<Overview teams={teams} asks={[]} asksProblem={null} actions={false} loaded neverPolled={false} />);
  const html = render();
  expect(html).toContain("lead working");
  expect(html).toContain("lead idle");
  teams[0]!.status = { ...teams[0]!.status, lead: null };
  expect(render()).toContain("no lead");
});
