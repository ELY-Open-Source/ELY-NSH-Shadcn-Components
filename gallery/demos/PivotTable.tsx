import { View } from "nsh";
import { PivotTable } from "ely/shadcn";
import { copy } from "../copy/data";
import { Section } from "../section";

const REGIONS = ["iad1", "fra1", "hnd1", "gru1"];
const MONTHS = copy.pivot.columns.split(" | ");
const BANDWIDTH = [
  [38.2, 41.6, 44.9, 52.3],
  [21.4, 22.8, 27.1, 30.5],
  [12.7, 15.2, 14.6, 19.8],
  [4.1, 6.3, 7.9, 9.4],
];

/** 0145 PivotTable: press a month or the total to sort the regions by it; heat tints each value by its size. */
export function Demo() {
  const usage = {
    label: copy.pivot.label,
    rowField: copy.pivot.row_field,
    columnField: copy.pivot.column_field,
    rows: REGIONS,
    columns: MONTHS,
    values: BANDWIDTH,
    total: copy.pivot.total,
  };
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <PivotTable {...usage} />
          <PivotTable {...usage} variant="heat" />
        </View>
      </Section>
    </View>
  );
}
