// What a data table remembers between visits: its column widths and its sort
// order, per table kind, in localStorage. Pure, apart from the storage it is given.

import { z } from "zod";

/** Narrower than this and a header's sort arrow and resize handle no longer fit. */
export const MIN_COLUMN_PX = 48;
/** A wider column is almost certainly a stray drag, not a choice. */
export const MAX_COLUMN_PX = 1600;

const Width = z.number().finite().min(MIN_COLUMN_PX).max(MAX_COLUMN_PX);

export const SavedTable = z.object({
  sizing: z.record(z.string(), Width).default({}),
  sorting: z.array(z.object({ id: z.string(), desc: z.boolean() })).max(8).default([]),
});
export type SavedTable = z.infer<typeof SavedTable>;

const EMPTY: SavedTable = { sizing: {}, sorting: [] };

/** The key changes with the stored shape, so an older shape is never read as the new one. */
export const storageKey = (table: string) => `teamwire.table.v1.${table}`;

/** The part of `Storage` this file uses, so tests can pass a plain object. */
export type TableStorage = Pick<Storage, "getItem" | "setItem" | "removeItem">;

/** The browser's storage, or null where there is none (bun tests, server rendering) or it is blocked. */
export function browserStorage(): TableStorage | null {
  try {
    return typeof localStorage === "undefined" ? null : localStorage;
  } catch {
    return null;
  }
}

/**
 * What was saved for this table. Text that is not JSON or not this shape
 * reads as nothing saved. A column that the table no longer has is dropped, so
 * a renamed column cannot keep an old width or sort.
 */
export function loadTable(store: TableStorage | null, table: string, columns: readonly string[]): SavedTable {
  let text: string | null = null;
  try {
    text = store?.getItem(storageKey(table)) ?? null;
  } catch {
    return EMPTY;
  }
  if (text === null) return EMPTY;
  let json: unknown;
  try {
    json = JSON.parse(text);
  } catch {
    return EMPTY;
  }
  const parsed = SavedTable.safeParse(json);
  if (!parsed.success) return EMPTY;
  const known = new Set(columns);
  return {
    sizing: Object.fromEntries(Object.entries(parsed.data.sizing).filter(([id]) => known.has(id))),
    sorting: parsed.data.sorting.filter((s) => known.has(s.id)),
  };
}

/** Saves the table's state, or removes the entry when nothing differs from the defaults. Storage errors are ignored: the table still works, it only forgets. */
export function saveTable(store: TableStorage | null, table: string, state: SavedTable): void {
  if (!store) return;
  try {
    if (Object.keys(state.sizing).length === 0 && state.sorting.length === 0) store.removeItem(storageKey(table));
    else store.setItem(storageKey(table), JSON.stringify(state));
  } catch {
    // A full or blocked storage only costs the saved widths.
  }
}

/** A width kept inside the limits, whole pixels. */
export const clampWidth = (px: number, min = MIN_COLUMN_PX): number => Math.round(Math.min(MAX_COLUMN_PX, Math.max(min, px)));

/** True when a row's text holds every word of the filter, in any order and any column. Case is ignored. */
export function matchesFilter(text: string, filter: string): boolean {
  const words = filter.toLowerCase().split(/\s+/).filter((w) => w !== "");
  const hay = text.toLowerCase();
  return words.every((w) => hay.includes(w));
}
