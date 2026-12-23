import { signal, Text, View } from "nsh";
import { DataTable } from "ely/shadcn";
import { copy, fill } from "../copy/data";
import { Section } from "../section";

const ROWS = 100_000;
const SYMBOLS = ["AAPL", "MSFT", "NVDA", "TSLA", "AMZN", "META", "GOOG", "0700.HK"];
const columns = [copy.table.id, copy.table.symbol, copy.table.side, copy.table.qty, copy.table.price];

/** Deterministic rows, so every target shows the same table. */
const rows = Array.from({ length: ROWS }, (_, i) => [
  `#${String(i).padStart(6, "0")}`,
  SYMBOLS[i % SYMBOLS.length],
  i % 3 === 0 ? copy.table.sell : copy.table.buy,
  String(((i * 37) % 900) + 100),
  (((i * 7919) % 50000) / 100 + 10).toFixed(2),
]);

const RACK = copy.datatable.columns.split(" | ");
const MODULES = copy.datatable.rows.split(" | ").map((row) => row.split(" / "));
const FEED = copy.vtable.columns.split(" | ");
const CHANNELS = copy.vtable.channels.split(" | ");
const LEVELS = copy.vtable.levels.split(" | ");
const TELEMETRY = Array.from({ length: ROWS }, (_, i) => [
  String(i),
  `${String(Math.floor(i / 3600) % 24).padStart(2, "0")}:${String(Math.floor(i / 60) % 60).padStart(2, "0")}:${String(i % 60).padStart(2, "0")}`,
  CHANNELS[i % CHANNELS.length],
  LEVELS[(i * 7) % LEVELS.length],
]);

/** 0141 DataTable: 100,000 rows; press a header to sort, a row to select; the ledger is the 0142 VirtualTable. */
export function Demo() {
  const selected = signal("");
  const picked = signal(0);
  return (
    <View class="gap-6">
      <Section title={fill(copy.table.count, { n: ROWS.toLocaleString("en-US") })}>
        <View class="gap-2">
          <DataTable label={copy.table.label} columns={columns} rows={rows} onSelect={({ value }) => selected.set(rows[value][0])} />
          <Text class="font-mono text-xs text-foreground">{fill(copy.table.selected, { id: selected() })}</Text>
        </View>
      </Section>
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <DataTable label={copy.table.label} columns={columns} rows={rows.slice(0, 8)} variant="striped" size="small" />
          <View class="gap-2">
            <DataTable label={copy.datatable.label} columns={RACK} rows={MODULES} sort={copy.datatable.sort_a11y} empty={copy.datatable.empty} onSelect={() => picked.set(1)} />
            <Text class="font-mono text-xs text-foreground">{fill(copy.datatable.selected, { n: picked() })}</Text>
          </View>
        </View>
      </Section>
      <Section title={fill(copy.vtable.count, { n: ROWS.toLocaleString("en-US") })}>
        <DataTable label={copy.vtable.label} columns={FEED} rows={TELEMETRY} variant="ledger" size="small" />
      </Section>
      <Section title={copy.sections.states}>
        <DataTable label={copy.datatable.label} columns={RACK} rows={[]} sort={copy.datatable.sort_a11y} empty={copy.datatable.empty} />
      </Section>
    </View>
  );
}
