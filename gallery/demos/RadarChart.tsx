import { View } from "nsh";
import { RadarChart } from "ely/shadcn";
import { copy } from "../copy/charts";
import { Section } from "../section";

const AXES = copy.radarchart.axes.split(" | ");
const PAGES = copy.radarchart.pages.split(" | ");
const SCORES = [
  [92, 88, 76, 95, 84, 90],
  [71, 94, 88, 78, 62, 97],
];

/** 0220 RadarChart: two pages on six scores; point at the chart or press a score to compare them. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.radarchart.filled}>
        <View class="w-full max-w-md">
          <RadarChart label={copy.radarchart.scores} axes={AXES} series={PAGES} values={SCORES} />
        </View>
      </Section>
      <Section title={copy.radarchart.outline}>
        <View class="w-full max-w-md">
          <RadarChart label={copy.radarchart.scores} axes={AXES} series={PAGES} values={SCORES} variant="outline" />
        </View>
      </Section>
    </View>
  );
}
