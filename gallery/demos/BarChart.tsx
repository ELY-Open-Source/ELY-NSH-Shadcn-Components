import { View } from "nsh";
import { BarChart } from "ely/shadcn";
import { copy } from "../copy/charts";
import { Section } from "../section";

const PROJECTS = ["web", "docs", "api", "admin", "blog", "status"];
const MINUTES = [
  [420, 186, 312, 144, 96, 38],
  [268, 94, 205, 121, 42, 12],
];
const BANDWIDTH = [
  [182, 96, 24, 31, 68, 9],
  [74, 12, 141, 46, 8, 4],
  [58, 34, 6, 12, 41, 0],
];
const SECONDS = Array.from({ length: 240 }, (_, i) => Math.round(48 + 26 * Math.sin(i * 2.4) * Math.cos(i * 0.9) + ((i * 37) % 23) + (i % 17 === 0 ? 40 : 0)));

/** 0213 BarChart, with 0214 StackedBarChart and 0222 Histogram as its variants. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.barchart.grouped}>
        <View class="w-full max-w-xl">
          <BarChart label={copy.barchart.minutes} series={copy.linechart.environments.split(" | ")} values={MINUTES} categories={PROJECTS} unit="min" />
        </View>
      </Section>
      <Section title={copy.barchart.stacked}>
        <View class="w-full max-w-xl">
          <BarChart label={copy.barchart.bandwidth} series={copy.barchart.kinds.split(" | ")} values={BANDWIDTH} categories={PROJECTS} unit="GB" variant="stacked" />
        </View>
      </Section>
      <Section title={copy.barchart.histogram}>
        <View class="w-full max-w-xl">
          <BarChart label={copy.barchart.durations} series={[copy.barchart.builds]} values={[SECONDS]} unit="s" variant="histogram" />
        </View>
      </Section>
    </View>
  );
}
