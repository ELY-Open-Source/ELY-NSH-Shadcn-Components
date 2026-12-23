import { View } from "nsh";
import { PieChart } from "ely/shadcn";
import { copy } from "../copy/charts";
import { Section } from "../section";

const SLICES = copy.piechart.slices.split(" | ");

/** 0215 PieChart: the slice under the pointer lifts out and a legend key picks one by touch; DonutChart (0216) reads the share in its hole. */
export function Demo() {
  return (
    <View class="gap-6 w-full max-w-96">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <PieChart label={copy.piechart.label} slices={SLICES} values={[22, 18, 9, 31, 20]} total={copy.piechart.total} />
          <PieChart label={copy.piechart.donut_label} slices={SLICES} values={[512, 256, 128, 768, 384]} total={copy.piechart.total} variant="donut" />
        </View>
      </Section>
    </View>
  );
}
