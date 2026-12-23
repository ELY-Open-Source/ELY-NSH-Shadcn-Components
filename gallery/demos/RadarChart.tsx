import { View } from "nsh";
import { RadarChart } from "ely/shadcn";
import { copy } from "../copy/charts";
import { Section } from "../section";

const AXES = copy.radarchart.axes.split(" | ");
const SERIES = copy.radarchart.series.split(" | ");
const VALUES = [[8, 6, 7, 9, 5, 8], [6, 9, 5, 6, 8, 7]];

/** 0220 RadarChart: polygons draw out from the center; an axis name picks its spoke by touch or keys. */
export function Demo() {
  return (
    <View class="gap-6 w-full max-w-96">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <RadarChart label={copy.radarchart.label} axes={AXES} series={SERIES} values={VALUES} />
          <RadarChart label={copy.radarchart.label} axes={AXES} series={SERIES} values={VALUES} variant="outline" />
        </View>
      </Section>
    </View>
  );
}
