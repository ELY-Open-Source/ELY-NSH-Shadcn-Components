import { signal, View } from "nsh";
import { ChartLegend, LineChart } from "ely/shadcn";
import { copy } from "../copy/charts";
import { Section } from "../section";

const REGIONS = ["iad1", "fra1", "hnd1", "syd1"];
const MINUTES = Array.from({ length: 12 }, (_, i) => `14:${String(i * 5).padStart(2, "0")}`);
const LATENCY = REGIONS.map((_, region) => MINUTES.map((_, i) => Math.round(86 + region * 31 + Math.sin(i / 1.6 + region) * 16)));

/** 0229 ChartLegend: a hidden series gives the chart no values, so the others keep their colors. */
export function Demo() {
  const hidden = signal<number[]>([]);
  const toggle = ({ index, shown }: { index: number; shown: boolean }) => hidden.set(shown ? hidden().filter((at) => at !== index) : [...hidden(), index]);
  return (
    <View class="gap-8">
      <Section title={copy.legend.row}>
        <View class="w-full max-w-xl gap-4">
          <LineChart label={copy.linechart.latency} series={REGIONS} values={LATENCY.map((values, i) => (hidden().includes(i) ? [] : values))} ticks={MINUTES} unit="ms" />
          <ChartLegend label={copy.legend.label} items={REGIONS} hidden={copy.legend.hidden_a11y} onToggle={toggle} />
        </View>
      </Section>
      <Section title={copy.legend.column}>
        <View class="w-40">
          <ChartLegend label={copy.legend.label} items={REGIONS} hidden={copy.legend.hidden_a11y} variant="column" />
        </View>
      </Section>
    </View>
  );
}
