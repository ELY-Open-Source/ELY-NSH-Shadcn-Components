import { View } from "nsh";
import { PivotTable } from "ely/shadcn";
import { copy } from "../copy/data";
import { Section } from "../section";

const ROWS = copy.pivot.rows.split(" | ");
const COLUMNS = copy.pivot.columns.split(" | ");
const VALUES = ROWS.map((_, r) => COLUMNS.map((_, c) => ((r * 7 + c * 13) % 9) * 40 + 60));

/** 0145 PivotTable: header presses cycle the sort; heat shades each cell by its share of the peak. */
export function Demo() {
  const table = (variant?: "plain") => (
    <PivotTable label={copy.pivot.label} rowField={copy.pivot.row_field} columnField={copy.pivot.column_field} rows={ROWS} columns={COLUMNS} values={VALUES} total={copy.pivot.total} variant={variant} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {table()}
          {table("plain")}
        </View>
      </Section>
    </View>
  );
}
