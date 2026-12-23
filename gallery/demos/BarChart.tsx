import { cleanup, signal, View } from "nsh";
import { BarChart } from "ely/shadcn";
import { copy } from "../copy/charts";
import { Section } from "../section";

const SERIES = copy.barchart.series.split(" | ");
const SLOTS = copy.barchart.categories.split(" | ");
const draw = () => SERIES.map((_, s) => SLOTS.map(() => Math.round(120 + Math.random() * 380 * (s + 1) / SERIES.length)));
const JITTER = Array.from({ length: 240 }, (_, i) => Math.round((Math.sin(i * 12.9898) * 43758.5453 % 1 + Math.sin(i * 78.233) * 0.5) * 40 + 60));

/** 0213 BarChart: bars grow in one after another and the rest dim under the cross line; StackedBarChart (0214) stacks the rails, Histogram (0222) counts jitter samples into bins. */
export function Demo() {
  const values = signal(draw());
  const timer = setInterval(() => values.set(draw()), 2400);
  cleanup(() => clearInterval(timer));
  return (
    <View class="gap-6 w-full max-w-96">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <BarChart label={copy.barchart.label} series={SERIES} values={values()} categories={SLOTS} unit={copy.barchart.unit} />
          <BarChart label={copy.barchart.stacked_label} series={SERIES} values={values()} categories={SLOTS} unit={copy.barchart.unit} variant="stacked" />
          <BarChart label={copy.barchart.histogram_label} values={[JITTER]} unit={copy.barchart.bins_unit} variant="histogram" />
        </View>
      </Section>
    </View>
  );
}
