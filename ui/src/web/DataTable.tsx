// The one data table of the dashboard, on TanStack Table: a click on a header
// sorts (Shift adds a second key), the box above filters rows, and a drag on a
// header's right edge resizes the column. Widths and sort order are saved per
// table kind, so a column widened on one team stays wide on every team.

import { useEffect, useMemo, useRef, useState, type CSSProperties, type KeyboardEvent, type ReactNode } from "react";
import {
  columnFilteringFeature,
  columnResizingFeature,
  columnSizingFeature,
  createFilteredRowModel,
  createSortedRowModel,
  globalFilteringFeature,
  rowPinningFeature,
  rowSortingFeature,
  sortFn_alphanumeric,
  sortFn_basic,
  tableFeatures,
  useTable,
  type ColumnDef,
  type ColumnSizingState,
  type RowData,
  type SortingState,
} from "@tanstack/react-table";
import { browserStorage, clampWidth, loadTable, matchesFilter, MAX_COLUMN_PX, MIN_COLUMN_PX, saveTable } from "./model/dataTable.ts";

const features = tableFeatures({
  rowSortingFeature,
  sortedRowModel: createSortedRowModel(),
  sortFns: { alphanumeric: sortFn_alphanumeric, basic: sortFn_basic },
  columnFilteringFeature,
  globalFilteringFeature,
  filteredRowModel: createFilteredRowModel(),
  columnSizingFeature,
  columnResizingFeature,
  rowPinningFeature,
});


export type { RowData };

/** One column. Columns are best kept at module scope: a new array each render rebuilds the table's models. */
export interface Column<T extends RowData> {
  id: string;
  header: string;
  /** What the column sorts by. Leave it out and the column does not sort. A null or undefined value sorts last. */
  sort?: (row: T) => string | number | null | undefined;
  /** The text the filter box searches. Defaults to the sort value. */
  text?: (row: T) => string | null | undefined;
  cell: (row: T) => ReactNode;
  /** Starting width in pixels, and the floor of a `grow` column. */
  size: number;
  minSize?: number;
  /** Right-aligned numbers. Implies `numeric`. */
  num?: boolean;
  /** Sorts as numbers, biggest first on the first click. */
  numeric?: boolean;
  /** Lets the text wrap. Without it the cell keeps one line and ends in "…". */
  wrap?: boolean;
  /**
   * Takes the width the other columns leave over. One per table: without one,
   * spare width would be shared out over every column and a drag would move
   * every edge at once. A grow column has no resize handle.
   */
  grow?: boolean;
  /** In the phone layout, where some tables become cards, this cell heads the card and carries no column label. */
  cardTitle?: boolean;
  className?: string;
}

export interface RowAttrs {
  id?: string;
  className?: string;
  /** Click or Enter on the row. The row becomes focusable. */
  onActivate?: () => void;
}

export interface DataTableProps<T extends RowData> {
  /** The table kind its widths and sort are saved under, such as `members`. Not per team. */
  name: string;
  /** Names the table for screen readers and the filter box: "Tokens by role". */
  label: string;
  columns: readonly Column<T>[];
  rows: readonly T[];
  rowKey: (row: T) => string;
  rowAttrs?: (row: T) => RowAttrs;
  /** Rows kept under the others whatever the sort or filter, such as the lead below the members. */
  pinnedBottom?: readonly string[];
  className?: string;
  /** Asks for a row to be shown: a filter that hides it is cleared, then it is scrolled to. Bump `n` to ask again. */
  reveal?: { id: string; n: number } | null;
}

export function DataTable<T extends RowData>({ name, label, columns, rows, rowKey, rowAttrs, pinnedBottom, className, reveal }: DataTableProps<T>) {
  const ids = useMemo(() => columns.map((c) => c.id), [columns]);
  const [saved] = useState(() => loadTable(browserStorage(), name, ids));
  const [sorting, setSorting] = useState<SortingState>(saved.sorting);
  const [columnSizing, setColumnSizing] = useState<ColumnSizingState>(saved.sizing);
  const [globalFilter, setGlobalFilter] = useState("");
  const byId = useMemo(() => new Map(columns.map((c) => [c.id, c])), [columns]);
  const filterColumn = columns.find((c) => c.sort !== undefined)?.id;
  // TanStack keeps its own copy of `data`; a fresh array each render would recompute every model.
  const data = useMemo(() => [...rows], [rows]);

  const defs = useMemo(
    () =>
      columns.map((c): ColumnDef<typeof features, T, unknown> => {
        const sort = c.sort;
        return {
          id: c.id,
          header: c.header,
          ...(sort ? { accessorFn: (row: T): string | number | undefined => sort(row) ?? undefined } : {}),
          size: c.size,
          minSize: c.minSize ?? MIN_COLUMN_PX,
          maxSize: MAX_COLUMN_PX,
          enableSorting: sort !== undefined,
          enableResizing: !c.grow,
          sortFn: c.num || c.numeric ? "basic" : "alphanumeric",
          sortDescFirst: c.num === true || c.numeric === true,
          sortUndefined: "last",
        };
      }),
    [columns],
  );

  const table = useTable({
    features,
    columns: defs,
    data,
    getRowId: (row) => rowKey(row),
    state: { sorting, columnSizing, globalFilter },
    onSortingChange: setSorting,
    onColumnSizingChange: setColumnSizing,
    onGlobalFilterChange: (u) => setGlobalFilter((old) => (typeof u === "function" ? u(old) : u) ?? ""),
    // The filter matches a row when every word is somewhere in the row, so it
    // runs once per row: one column takes part, and it reads them all. TanStack
    // filters only through a column with a value, so that is the first sortable one.
    getColumnCanGlobalFilter: (column) => column.id === filterColumn,
    globalFilterFn: (row, _columnId, filter) => matchesFilter(rowText(columns, row.original), String(filter)),
    columnResizeMode: "onChange",
    initialState: { rowPinning: { top: [], bottom: [...(pinnedBottom ?? [])] } },
    keepPinnedRows: true,
  });

  const resizing = table.state.columnResizing.isResizingColumn;
  useEffect(() => {
    // Saved once the drag ends, not on every pixel of it.
    if (resizing === false) saveTable(browserStorage(), name, { sizing: columnSizing, sorting });
  }, [name, columnSizing, sorting, resizing]);

  const centre = table.getCenterRows();
  const bottom = table.getBottomRows();
  const visible = [...centre, ...bottom];

  // Reveal: clear a filter that hides the row, then scroll to it once it is drawn.
  const revealed = useRef<number | null>(null);
  useEffect(() => {
    if (!reveal || revealed.current === reveal.n) return;
    if (visible.some((r) => r.id === reveal.id)) {
      revealed.current = reveal.n;
      const attrs = rowAttrs?.(visible.find((r) => r.id === reveal.id)!.original);
      if (attrs?.id) document.getElementById(attrs.id)?.scrollIntoView({ block: "center" });
    } else if (globalFilter !== "" && rows.some((r) => rowKey(r) === reveal.id)) {
      setGlobalFilter("");
    }
  });

  const pinnedCount = pinnedBottom?.length ?? 0;
  const total = rows.length - pinnedCount;
  const changed = sorting.length > 0 || Object.keys(columnSizing).length > 0;
  const leaves = table.getAllLeafColumns();

  const nudge = (id: string, by: number) => {
    const c = table.getColumn(id);
    if (!c) return;
    const min = byId.get(id)?.minSize ?? MIN_COLUMN_PX;
    table.setColumnSizing((old) => ({ ...old, [id]: clampWidth(c.getSize() + by, min) }));
  };
  const onHandleKey = (id: string) => (e: KeyboardEvent) => {
    const step = e.shiftKey ? 64 : 16;
    if (e.key === "ArrowLeft") nudge(id, -step);
    else if (e.key === "ArrowRight") nudge(id, step);
    else if (e.key === "Home" || e.key === "Enter") table.getColumn(id)?.resetSize();
    else return;
    e.preventDefault();
  };

  const renderRow = (row: (typeof visible)[number]) => {
    const attrs = rowAttrs?.(row.original) ?? {};
    const activate = attrs.onActivate;
    const cls = [attrs.className, activate ? "clickable" : null].filter(Boolean).join(" ") || undefined;
    return (
      <tr
        key={row.id}
        id={attrs.id}
        className={cls}
        tabIndex={activate ? 0 : undefined}
        onClick={activate}
        onKeyDown={activate ? (e) => e.target === e.currentTarget && e.key === "Enter" && activate() : undefined}
      >
        {leaves.map((col) => {
          const spec = byId.get(col.id)!;
          const cellCls = [spec.className, spec.num ? "num" : null, spec.wrap ? "wrap" : "one-line"].filter(Boolean).join(" ");
          return (
            // A one-line cell may end in "…", so its full text is also its tooltip.
            <td key={col.id} className={cellCls} data-label={spec.cardTitle ? undefined : spec.header} title={spec.wrap ? undefined : cellText(spec, row.original) || undefined}>
              {spec.cell(row.original)}
            </td>
          );
        })}
      </tr>
    );
  };

  return (
    <div className="data-table">
      <div className="table-tools">
        {filterColumn !== undefined && (
          <input
            type="search"
            className="table-filter"
            placeholder="Filter rows"
            aria-label={`Filter ${label.toLowerCase()}`}
            value={globalFilter}
            onChange={(e) => setGlobalFilter(e.target.value)}
          />
        )}
        <span className="sub" role="status">
          {globalFilter.trim() === "" ? `${total} ${total === 1 ? "row" : "rows"}` : `${centre.length} of ${total} rows`}
        </span>
        {changed && (
          <button
            className="link-btn"
            title="Back to the starting column widths and the original row order"
            onClick={() => {
              table.resetSorting(true);
              table.resetColumnSizing(true);
            }}
          >
            Reset columns
          </button>
        )}
      </div>
      <div className="table-wrap">
        {/* The sizer keeps the table at least as wide as its columns, so the grow column never shrinks below its own width. */}
        <div className="table-sizer" style={{ "--table-min": `${table.getTotalSize()}px` } as CSSProperties}>
          <table className={["sized", className].filter(Boolean).join(" ")} aria-label={label}>
            <colgroup>
              {leaves.map((col) => (
                <col key={col.id} style={byId.get(col.id)?.grow ? undefined : { width: `${col.getSize()}px` }} />
              ))}
            </colgroup>
            <thead>
              {table.getHeaderGroups().map((group) => (
                <tr key={group.id}>
                  {group.headers.map((header) => {
                    const col = header.column;
                    const spec = byId.get(col.id)!;
                    const sorted = col.getIsSorted();
                    const index = sorting.length > 1 && sorted ? col.getSortIndex() + 1 : null;
                    const handler = header.getResizeHandler();
                    return (
                      <th
                        key={header.id}
                        className={[spec.num ? "num" : null, col.getIsResizing() ? "resizing" : null].filter(Boolean).join(" ") || undefined}
                        aria-sort={sorted === "asc" ? "ascending" : sorted === "desc" ? "descending" : col.getCanSort() ? "none" : undefined}
                      >
                        {col.getCanSort() ? (
                          <button className="th-sort" onClick={col.getToggleSortingHandler()} title={`Sort by ${spec.header}. Shift-click to sort by a second column`}>
                            <span className="th-label">{spec.header}</span>
                            <span className="th-mark" aria-hidden="true">
                              {sorted === "asc" ? "▲" : sorted === "desc" ? "▼" : "↕"}
                              {index !== null && <sup>{index}</sup>}
                            </span>
                          </button>
                        ) : (
                          <span className="th-label">{spec.header}</span>
                        )}
                        {col.getCanResize() && (
                          <span
                            role="separator"
                            aria-orientation="vertical"
                            aria-label={`Resize the ${spec.header} column`}
                            aria-valuenow={col.getSize()}
                            aria-valuemin={spec.minSize ?? MIN_COLUMN_PX}
                            aria-valuemax={MAX_COLUMN_PX}
                            title="Drag to resize. Double-click for the starting width"
                            tabIndex={0}
                            className="col-resize"
                            onMouseDown={handler}
                            onTouchStart={handler}
                            onDoubleClick={() => col.resetSize()}
                            onClick={(e) => e.stopPropagation()}
                            onKeyDown={onHandleKey(col.id)}
                          />
                        )}
                      </th>
                    );
                  })}
                </tr>
              ))}
            </thead>
            <tbody>
              {centre.map(renderRow)}
              {centre.length === 0 && total > 0 && (
                <tr className="no-match">
                  <td colSpan={leaves.length} className="quiet">
                    No rows match “{globalFilter.trim()}”.
                  </td>
                </tr>
              )}
              {bottom.map(renderRow)}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
}

/** One cell's text for the filter and the tooltip: its `text`, else its sort value, else empty. */
function cellText<T extends RowData>(c: Column<T>, row: T): string {
  const t = c.text ? c.text(row) : c.sort?.(row);
  return t === null || t === undefined ? "" : String(t);
}

/** Every column's filter text for one row, joined. */
function rowText<T extends RowData>(columns: readonly Column<T>[], row: T): string {
  return columns.map((c) => cellText(c, row)).join("\n");
}
