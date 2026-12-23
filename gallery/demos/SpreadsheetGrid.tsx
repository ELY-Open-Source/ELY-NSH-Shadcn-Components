import { View } from "nsh";
import { SpreadsheetGrid } from "ely/shadcn";
import { copy } from "../copy/editors";
import { Section } from "../section";

const s = copy.spreadsheet;
const LABELS = [s.sheet, s.formula_a11y, s.cell_a11y, s.sum, s.avg];
const ROWS = s.sample_rows.split(" || ").map((row) => row.split(" | "));

/** 0267 SpreadsheetGrid: the selection frame glides between cells; a formula cell flashes when its sources change. */
export function Demo() {
  const grid = (variant?: "ledger") => <SpreadsheetGrid label={s.label} columns={s.sample_headers.split(" | ")} rows={[...ROWS, ["", "=AVG(B1:B4)", "=SUM(C1:C4)", "=AVG(D1:D4)", ""]]} labels={LABELS} variant={variant} />;
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {grid()}
          {grid("ledger")}
        </View>
      </Section>
    </View>
  );
}
