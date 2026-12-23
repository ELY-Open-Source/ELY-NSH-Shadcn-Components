import { View } from "nsh";
import { ChartTooltip } from "ely/shadcn";
import { copy } from "../copy/charts";
import { Section } from "../section";

const ROWS = copy.charttooltip.rows.split(" | ");

/** 0230 ChartTooltip: the card rises in on its leader line, its rows following one after another. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-6">
          <ChartTooltip title={copy.charttooltip.title} rows={ROWS} values={[-3.2, -14.8, 17.6]} unit={copy.gauge.unit} />
          <ChartTooltip title={copy.charttooltip.title} rows={ROWS} values={[-3.2, -14.8, 17.6]} unit={copy.gauge.unit} variant="inverse" />
        </View>
      </Section>
    </View>
  );
}
