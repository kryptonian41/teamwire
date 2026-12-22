import { expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import { mockClient, mockSnapshot } from "./api.ts";
import { Asks } from "./Asks.tsx";
import { ClientContext } from "./hooks.ts";

const asks = mockSnapshot(0).asks;
const render = (props: Partial<Parameters<typeof Asks>[0]> = {}) =>
  renderToStaticMarkup(
    <ClientContext.Provider value={mockClient}>
      <Asks asks={asks} problem={null} actions showTeam {...props} />
    </ClientContext.Provider>,
  );

test("each open question shows what the lead asks, recommends and waits on", () => {
  const html = render();
  expect(html).toContain('Questions for you <span class="count">2</span>');
  expect(html).toContain("Can refunds over 500 dollars skip the manual review step?");
  expect(html).toContain("keep the review until the fraud rules are checked");
  expect(html).toContain("the refund endpoint&#x27;s acceptance test");
  expect(html).toContain('href="#/team/payments"');
});

test("the answer button needs actions, and no question means no section", () => {
  expect(render()).toContain('aria-label="Answer a001 of Refund flow rewrite"');
  expect(render({ actions: false })).not.toContain("<button");
  expect(render({ asks: [] })).toBe("");
});

test("a list that may lack a question says so, also when it is empty", () => {
  const html = render({ asks: [], problem: "team beta could not be read" });
  expect(html).toContain("Some questions for you may be missing here: team beta could not be read");
  expect(render()).not.toContain("may be missing");
});

test("only a web link is a link: a path or a script URL is plain text", () => {
  expect(render()).toContain('<a href="https://example.com/payments/pull/12"');
  expect(render()).toContain("<code>/tmp/docs/report.md</code>");
  const html = render({ asks: [{ ...asks[0]!, link: "javascript:alert(1)" }] });
  expect(html).not.toContain('href="javascript');
  expect(html).toContain("<code>javascript:alert(1)</code>");
});
