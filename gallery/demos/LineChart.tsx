import { cleanup, signal, Text, View } from "nsh";
import { LineChart } from "ely/shadcn";
import { copy } from "../copy/charts";
import { Section } from "../section";

const SERIES = copy.linechart.series.split(" | ");
const TICKS = Array.from({ length: 12 }, (_, i) => String(i * 5).padStart(2, "0"));
const walk = (from: number) => Array.from({ length: 12 }, (_, i) => Math.round((from + Math.sin(i / 1.7 + from) * 6) * 10) / 10);

/** 0211 LineChart: traces draw in, then reshape as readings stream; AreaChart (0212) fills them to the baseline. Hover, drag a finger or press the arrow keys. */
export function Demo() {
  const values = signal([walk(-12), walk(-20)]);
  const row = signal(-1);
  const timer = setInterval(() => values.set(values().map((s) => [...s.slice(1), Math.round((s[s.length - 1] + (Math.random() - 0.5) * 6) * 10) / 10])), 1200);
  cleanup(() => clearInterval(timer));
  return (
    <View class="gap-6 w-full max-w-96">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <LineChart label={copy.linechart.label} series={SERIES} values={values()} ticks={TICKS} unit={copy.linechart.unit} onHover={({ index }) => row.set(index ?? -1)} />
          <Text class="font-mono text-xs text-foreground">{row() < 0 ? "" : TICKS[row()]}</Text>
          <LineChart label={copy.linechart.area_label} series={SERIES} values={values()} ticks={TICKS} unit={copy.linechart.unit} variant="area" />
        </View>
      </Section>
    </View>
  );
}
