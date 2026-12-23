import { View } from "nsh";
import { ChartTooltip } from "ely/shadcn";
import { copy } from "../copy/charts";
import { Section } from "../section";

/** 0230 ChartTooltip: the card of the charts on its own, for a chart you draw yourself. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-6">
          <ChartTooltip title="web" rows={copy.barchart.kinds.split(" | ")} values={[182, 74, 58]} unit="GB" />
          <ChartTooltip title={copy.charttooltip.time} rows={copy.linechart.environments.split(" | ")} values={[4610, 1440]} variant="line" />
        </View>
      </Section>
    </View>
  );
}
