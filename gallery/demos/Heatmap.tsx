import { View } from "nsh";
import { Heatmap } from "ely/shadcn";
import { copy } from "../copy/charts";
import { Section } from "../section";

const ROWS = ["A", "B", "C", "D", "E"];
const COLUMNS = ["1", "2", "3", "4", "5", "6", "7", "8"];
const VALUES = ROWS.map((_, r) => COLUMNS.map((_, c) => Math.round(25 + 30 * Math.exp(-((r - 2) ** 2 + (c - 4.5) ** 2) / 6))));
const LEGEND = [copy.heatmap.low, copy.heatmap.high];

/** 0219 Heatmap: cells sweep in along the diagonal; a press picks one and reads its value. Dots grows a dot per cell. */
export function Demo() {
  return (
    <View class="gap-6 w-full max-w-96">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <Heatmap label={copy.heatmap.label} rows={ROWS} columns={COLUMNS} values={VALUES} legend={LEGEND} />
          <Heatmap label={copy.heatmap.label} rows={ROWS} columns={COLUMNS} values={VALUES} legend={LEGEND} variant="dots" />
        </View>
      </Section>
    </View>
  );
}
