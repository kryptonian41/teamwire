import { ErrorNote, Loading, RoleLink } from "./components.tsx";
import { useClient, useLoad } from "./hooks.ts";
import { DataTable, type Column, type RowData } from "./DataTable.tsx";
import { countText, usageTotal, type Usage } from "./model/memberEvents.ts";
import { tokenTable, type TokenRow } from "./model/tokens.ts";

/** Token totals of the team per role and per model, from `teamwire metrics <team>`. */
export function Tokens({ team, refresh }: { team: string; refresh: string }) {
  const client = useClient();
  const metrics = useLoad(() => client.teamMetrics(team), team, refresh);
  const table = metrics.data ? tokenTable(metrics.data.metrics, team) : null;
  return (
    <section aria-labelledby="tokens-h">
      <h2 id="tokens-h">Tokens</h2>
      {metrics.loading && <Loading what="tokens" />}
      {metrics.error && <ErrorNote>{metrics.error}</ErrorNote>}
      {metrics.data && metrics.data.errors.length > 0 && <ErrorNote>{metrics.data.errors.join("; ")}</ErrorNote>}
      {table && table.byRole.length === 0 && <p className="quiet">No token use recorded for this team.</p>}
      {table && table.byRole.length > 0 && (
        <>
          <h3>By role <span className="count">{table.byRole.length}</span></h3>
          <TokenTable heading="Role" rows={table.byRole} links />
          <h3>By model <span className="count">{table.byModel.length}</span></h3>
          <TokenTable heading="Model" rows={table.byModel} />
          <p className="sub">
            All members: {countText(usageTotal(table.total))} tokens. Cache reads are counted again on every request, so they dominate the total.
          </p>
        </>
      )}
    </section>
  );
}

const FIELDS = [
  { id: "input", long: "Input", short: "In", size: 110, small: 64, get: (u: Usage) => u.input },
  { id: "output", long: "Output", short: "Out", size: 110, small: 70, get: (u: Usage) => u.output },
  { id: "cacheRead", long: "Cache read", short: "Cache read", size: 130, small: 108, get: (u: Usage) => u.cacheRead },
  { id: "cacheCreation", long: "Cache creation", short: "Cache written", size: 150, small: 124, get: (u: Usage) => u.cacheCreation },
  { id: "total", long: "Total", short: "Total", size: 120, small: 80, get: usageTotal },
] as const;

/**
 * Input, output, cache and total token columns for any row that holds a
 * `Usage`. `short` gives the drawer's narrower labels and widths, so all five
 * fit beside the model in its 590 px.
 */
export const usageColumns = <T extends RowData,>(usage: (r: T) => Usage, short = false): Column<T>[] =>
  FIELDS.map((f) => ({
    id: f.id,
    header: short ? f.short : f.long,
    size: short ? f.small : f.size,
    num: true,
    className: f.id === "total" ? "total" : undefined,
    sort: (r: T) => f.get(usage(r)),
    text: (r: T) => countText(f.get(usage(r))),
    cell: (r: T) => countText(f.get(usage(r))),
  }));

const keyColumn = (header: string, links: boolean): Column<TokenRow> => ({
  id: "key",
  header,
  size: 200,
  grow: true,
  sort: (r) => r.key,
  cardTitle: true,
  cell: (r) => (links ? <RoleLink role={r.key} /> : r.key),
});
const BY_ROLE: Column<TokenRow>[] = [keyColumn("Role", true), ...usageColumns<TokenRow>((r) => r.usage)];
const BY_MODEL: Column<TokenRow>[] = [keyColumn("Model", false), ...usageColumns<TokenRow>((r) => r.usage)];

/** `links` makes each row key a role link to its drawer. */
function TokenTable({ heading, rows, links = false }: { heading: string; rows: TokenRow[]; links?: boolean }) {
  return (
    <DataTable
      name={links ? "tokens-role" : "tokens-model"}
      label={`Tokens by ${heading.toLowerCase()}`}
      className="token-table"
      columns={links ? BY_ROLE : BY_MODEL}
      rows={rows}
      rowKey={(r) => r.key}
    />
  );
}
