import { View } from "nsh";
import { DataTable } from "ely/shadcn";
import { copy, fill } from "../copy/data";
import { Section } from "../section";

const COLUMNS = copy.table.columns.split(" | ");
const [PRODUCTION, PREVIEW] = copy.table.environments.split(" | ");
const DEPLOYMENTS = [
  ["dpl_9Kx2Tq", "acme-web", PRODUCTION, "42", "18,204"],
  ["dpl_4mVb7c", "acme-api", PRODUCTION, "31", "96,310"],
  ["dpl_Zp81Lw", "acme-web", PREVIEW, "44", "212"],
  ["dpl_h2RsN0", "acme-docs", PRODUCTION, "18", "4,087"],
  ["dpl_Q6yJd3", "acme-api", PREVIEW, "29", "58"],
  ["dpl_uW5eXa", "acme-status", PRODUCTION, "12", "1,940"],
];

const COUNT = 100_000;
const REQUESTS = copy.vtable.columns.split(" | ");
const ROUTES = [
  ["GET", "/api/projects", "200"],
  ["POST", "/api/deployments", "201"],
  ["GET", "/docs/domains", "304"],
  ["GET", "/api/usage", "200"],
  ["POST", "/api/checkout", "500"],
];
const time = (s: number) => [Math.floor(s / 3600) % 24, Math.floor(s / 60) % 60, s % 60].map((n) => String(n).padStart(2, "0")).join(":");
const LOG = Array.from({ length: COUNT }, (_, i) => [time(i), ...ROUTES[(i * 7) % ROUTES.length], String(((i * 7919) % 480) + 12)]);

/** 0141 DataTable, with 0142 VirtualTable as its ledger variant: press a title to sort, a row to choose it. */
export function Demo() {
  const deployments = { label: copy.table.label, columns: COLUMNS, sort: copy.table.sort_a11y, empty: copy.table.empty };
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <DataTable {...deployments} rows={DEPLOYMENTS} />
          <DataTable {...deployments} rows={DEPLOYMENTS} variant="striped" />
        </View>
      </Section>
      <Section title={fill(copy.vtable.count, { n: COUNT.toLocaleString("en-US") })}>
        <DataTable label={copy.vtable.label} columns={REQUESTS} rows={LOG} sort={copy.table.sort_a11y} variant="ledger" size="small" />
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <DataTable {...deployments} rows={DEPLOYMENTS.slice(0, 3)} size="small" />
          <DataTable {...deployments} rows={DEPLOYMENTS.slice(0, 3)} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <DataTable {...deployments} rows={[]} />
      </Section>
    </View>
  );
}
