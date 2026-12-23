import { View } from "nsh";
import { PieChart } from "ely/shadcn";
import { copy } from "../copy/charts";
import { Section } from "../section";

const REGIONS = ["iad1", "fra1", "hnd1", "gru1", "syd1"];

/** 0215 PieChart, with 0216 DonutChart as its donut variant. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.piechart.donut}>
        <View class="w-full max-w-lg">
          <PieChart label={copy.piechart.regions} slices={REGIONS} values={[48200, 31400, 22600, 11800, 6900]} total={copy.piechart.total} variant="donut" />
        </View>
      </Section>
      <Section title={copy.piechart.pie}>
        <View class="w-full max-w-lg">
          <PieChart label={copy.piechart.devices} slices={copy.piechart.kinds.split(" | ")} values={[5840, 3920, 610]} />
        </View>
      </Section>
    </View>
  );
}
