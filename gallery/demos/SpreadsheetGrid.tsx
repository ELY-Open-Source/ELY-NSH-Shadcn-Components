import { View } from "nsh";
import { SpreadsheetGrid } from "ely/shadcn";
import { copy } from "../copy/editors";
import { Section } from "../section";

const s = copy.spreadsheet;
const COLUMNS = s.sample_headers.split(" | ");
const LABELS = [s.sheet, s.formula_a11y, s.cell_a11y, s.sum, s.avg];
const ROWS = [
  ["acme-web", "482000", "128.4", "=C1*0.15", "iad1"],
  ["acme-docs", "96500", "31.2", "=C2*0.15", "iad1"],
  ["checkout", "214800", "18.6", "=C3*0.15", "fra1"],
  ["status-page", "12400", "2.4", "=C4*0.15", "hnd1"],
  [s.total, "=SUM(B1:B4)", "=SUM(C1:C4)", "=SUM(D1:D4)", ""],
];

/** 0267 SpreadsheetGrid: choose a cell and edit it in the bar; formulas follow, the selection is summed under the sheet. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <SpreadsheetGrid label={s.label} columns={COLUMNS} rows={ROWS} selected={[0, 3, 3, 3]} labels={LABELS} />
      </Section>
      <Section title={copy.looks.ledger}>
        <SpreadsheetGrid label={s.label} columns={COLUMNS} rows={ROWS} labels={LABELS} variant="ledger" />
      </Section>
    </View>
  );
}
