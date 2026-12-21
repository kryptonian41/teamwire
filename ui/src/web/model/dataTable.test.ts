import { expect, test } from "bun:test";
import { clampWidth, loadTable, matchesFilter, MAX_COLUMN_PX, MIN_COLUMN_PX, saveTable, storageKey, type TableStorage } from "./dataTable.ts";

function memory(initial: Record<string, string> = {}): TableStorage & { data: Map<string, string> } {
  const data = new Map(Object.entries(initial));
  return {
    data,
    getItem: (k) => data.get(k) ?? null,
    setItem: (k, v) => void data.set(k, v),
    removeItem: (k) => void data.delete(k),
  };
}

const COLS = ["time", "id", "from"];

test("a saved table reads back, minus columns the table no longer has", () => {
  const store = memory({
    [storageKey("messages")]: JSON.stringify({ sizing: { time: 140, gone: 300 }, sorting: [{ id: "gone", desc: true }, { id: "from", desc: false }] }),
  });
  expect(loadTable(store, "messages", COLS)).toEqual({ sizing: { time: 140 }, sorting: [{ id: "from", desc: false }] });
});

test("anything that is not the saved shape reads as nothing saved", () => {
  const empty = { sizing: {}, sorting: [] };
  expect(loadTable(null, "messages", COLS)).toEqual(empty);
  expect(loadTable(memory(), "messages", COLS)).toEqual(empty);
  expect(loadTable(memory({ [storageKey("messages")]: "{not json" }), "messages", COLS)).toEqual(empty);
  expect(loadTable(memory({ [storageKey("messages")]: JSON.stringify({ sizing: { time: "wide" } }) }), "messages", COLS)).toEqual(empty);
  // A width outside the limits is a corrupt entry, not a choice to keep.
  expect(loadTable(memory({ [storageKey("messages")]: JSON.stringify({ sizing: { time: 5 } }) }), "messages", COLS)).toEqual(empty);
  expect(loadTable(memory({ [storageKey("messages")]: JSON.stringify({ sizing: { time: MAX_COLUMN_PX + 1 } }) }), "messages", COLS)).toEqual(empty);
  const throwing: TableStorage = {
    getItem: () => {
      throw new Error("blocked");
    },
    setItem: () => {},
    removeItem: () => {},
  };
  expect(loadTable(throwing, "messages", COLS)).toEqual(empty);
});

test("saving the defaults removes the entry, so a reset leaves nothing behind", () => {
  const store = memory();
  saveTable(store, "members", { sizing: { state: 160 }, sorting: [] });
  expect(JSON.parse(store.data.get(storageKey("members"))!)).toEqual({ sizing: { state: 160 }, sorting: [] });
  saveTable(store, "members", { sizing: {}, sorting: [] });
  expect(store.data.has(storageKey("members"))).toBe(false);
});

test("a storage that refuses a write does not break the table", () => {
  const full: TableStorage = {
    getItem: () => null,
    setItem: () => {
      throw new Error("QuotaExceededError");
    },
    removeItem: () => {},
  };
  expect(() => saveTable(full, "members", { sizing: { state: 160 }, sorting: [] })).not.toThrow();
  expect(() => saveTable(null, "members", { sizing: { state: 160 }, sorting: [] })).not.toThrow();
});

test("widths stay inside the limits, in whole pixels", () => {
  expect(clampWidth(10)).toBe(MIN_COLUMN_PX);
  expect(clampWidth(10, 90)).toBe(90);
  expect(clampWidth(123.6)).toBe(124);
  expect(clampWidth(99_999)).toBe(MAX_COLUMN_PX);
});

test("the filter needs every word somewhere in the row, in any order and case", () => {
  const row = "m007\nfinding\naudit\nstats acked, linked acked";
  expect(matchesFilter(row, "")).toBe(true);
  expect(matchesFilter(row, "   ")).toBe(true);
  expect(matchesFilter(row, "AUDIT")).toBe(true);
  expect(matchesFilter(row, "linked finding")).toBe(true);
  expect(matchesFilter(row, "linked question")).toBe(false);
});
