import { afterEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import { DataTable, type Column } from "./DataTable.tsx";
import { storageKey } from "./model/dataTable.ts";

interface Row {
  role: string;
  tokens: number | null;
}

const COLUMNS: Column<Row>[] = [
  { id: "role", header: "Role", size: 120, grow: true, sort: (r) => r.role, cell: (r) => r.role },
  { id: "tokens", header: "Tokens", size: 140, num: true, sort: (r) => r.tokens, cell: (r) => r.tokens ?? "—" },
  { id: "note", header: "Note", size: 90, cell: () => "x" },
];

const ROWS: Row[] = [
  { role: "api", tokens: 20 },
  { role: "web", tokens: null },
  { role: "ledger", tokens: 300 },
  { role: "lead", tokens: null },
];

const render = (extra: { pinnedBottom?: string[] } = {}) =>
  renderToStaticMarkup(<DataTable name="t" label="Members" columns={COLUMNS} rows={ROWS} rowKey={(r) => r.role} {...extra} />);
const order = (html: string) => [...html.matchAll(/<tr[^>]*><td[^>]*>([a-z0-9]+)<\/td>/g)].map((m) => m[1]);

/** Puts a saved state where the table looks for it, as the browser would hold it. */
function withSaved(state: unknown) {
  const data = new Map([[storageKey("t"), JSON.stringify(state)]]);
  Object.defineProperty(globalThis, "localStorage", {
    configurable: true,
    value: { getItem: (k: string) => data.get(k) ?? null, setItem: () => {}, removeItem: () => {} },
  });
}
afterEach(() => {
  Reflect.deleteProperty(globalThis, "localStorage");
});

test("each column gets its width, except the grow column, and the sizer holds their sum", () => {
  const html = render();
  expect(html).toContain('<colgroup><col/><col style="width:140px"/><col style="width:90px"/></colgroup>');
  expect(html).toContain('style="--table-min:350px"');
  expect(html).toContain('<table class="sized" aria-label="Members">');
});

test("a column without a sort value has no sort button and no aria-sort", () => {
  const html = render();
  expect(html).toContain('<th aria-sort="none"><button class="th-sort"');
  expect(html).toContain('<th><span class="th-label">Note</span>');
  // Only the grow column has no resize handle.
  expect(html.match(/role="separator"/g)?.length).toBe(2);
  expect(html).toContain('aria-label="Resize the Tokens column"');
});

test("rows keep their given order until a sort is chosen", () => {
  expect(order(render())).toEqual(["api", "web", "ledger", "lead"]);
});

test("a saved sort applies on load; a missing value sorts last either way; a pinned row stays last", () => {
  withSaved({ sizing: { tokens: 200 }, sorting: [{ id: "tokens", desc: true }] });
  const html = render({ pinnedBottom: ["lead"] });
  expect(order(html)).toEqual(["ledger", "api", "web", "lead"]);
  expect(html).toContain('<th class="num" aria-sort="descending">');
  expect(html).toContain('<col style="width:200px"/>');
  expect(html).toContain("Reset columns");
  // The pinned row is not counted as one of the table's rows.
  expect(html).toContain(">3 rows<");
  withSaved({ sizing: {}, sorting: [{ id: "tokens", desc: false }] });
  expect(order(render({ pinnedBottom: ["lead"] }))).toEqual(["api", "ledger", "web", "lead"]);
});

test("names sort the way people count: m9 before m10", () => {
  const rows = ["m10", "m9", "m100"].map((role) => ({ role, tokens: null }));
  withSaved({ sorting: [{ id: "role", desc: false }] });
  const html = renderToStaticMarkup(<DataTable name="t" label="Ids" columns={COLUMNS} rows={rows} rowKey={(r) => r.role} />);
  expect(order(html)).toEqual(["m9", "m10", "m100"]);
});
