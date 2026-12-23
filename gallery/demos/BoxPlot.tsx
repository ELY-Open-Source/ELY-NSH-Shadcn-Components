import { View } from "nsh";
import { BoxPlot } from "ely/shadcn";
import { copy } from "../copy/charts";
import { Section } from "../section";

const REGIONS = ["iad1", "fra1", "hnd1", "gru1", "syd1"];
const SAMPLES = REGIONS.map((_, region) =>
  Array.from({ length: 40 }, (_, i) => Math.round(70 + region * 22 + Math.sin((i + 1) * (region + 2) * 1.31) * (16 + region * 6) + (i % 19 === 0 ? 74 : 0))),
);
const STATS = copy.boxplot.stats.split(" | ");

/** 0223 BoxPlot: point at a region for its five numbers. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.boxplot.box}>
        <View class="w-full max-w-xl">
          <BoxPlot label={copy.boxplot.latency} groups={REGIONS} values={SAMPLES} unit="ms" stats={STATS} />
        </View>
      </Section>
      <Section title={copy.boxplot.points}>
        <View class="w-full max-w-xl">
          <BoxPlot label={copy.boxplot.latency} groups={REGIONS} values={SAMPLES} unit="ms" stats={STATS} variant="points" />
        </View>
      </Section>
    </View>
  );
}
