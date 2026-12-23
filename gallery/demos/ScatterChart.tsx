import { View } from "nsh";
import { ScatterChart } from "ely/shadcn";
import { copy } from "../copy/charts";
import { Section } from "../section";

const SERIES = copy.scatterchart.series.split(" | ");
const UNITS = [copy.scatterchart.x_unit, copy.scatterchart.y_unit];
const POINTS = Array.from({ length: 36 }, (_, i) => {
  const s = i % 2;
  const gain = 6 + ((i * 37) % 54);
  return [s, gain, Math.round((-128 + gain * (0.4 + s * 0.3) + ((i * 53) % 9)) * 10) / 10, 1 + ((i * 7) % 9)];
});

/** 0217 ScatterChart: points pop in one after another; the one under the pointer or the finger reads out. BubbleChart (0218) sizes each by its third value. */
export function Demo() {
  return (
    <View class="gap-6 w-full max-w-96">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <ScatterChart label={copy.scatterchart.label} series={SERIES} points={POINTS} units={UNITS} />
          <ScatterChart label={copy.scatterchart.bubble_label} series={SERIES} points={POINTS.slice(0, 14)} units={UNITS} variant="bubble" />
        </View>
      </Section>
    </View>
  );
}
