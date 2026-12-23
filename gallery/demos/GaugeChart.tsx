import { cleanup, signal, View } from "nsh";
import { GaugeChart } from "ely/shadcn";
import { copy } from "../copy/charts";
import { Section } from "../section";

const MARKS = [copy.gauge.low, copy.gauge.high];

/** 0228 GaugeChart: the arc and the needle sweep round to each reading; the last tenth of the scale is redlined. */
export function Demo() {
  const level = signal(14.2);
  const timer = setInterval(() => level.set(Math.round(Math.random() * 240) / 10), 1600);
  cleanup(() => clearInterval(timer));
  const gauge = (variant?: "meter", size?: "small" | "large") => <GaugeChart label={copy.gauge.label} value={level()} max={24} unit={copy.gauge.unit} marks={MARKS} variant={variant} size={size} />;
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-6">
          {gauge()}
          {gauge("meter")}
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap gap-6 items-end">
          {gauge(undefined, "small")}
          {gauge("meter", "large")}
        </View>
      </Section>
    </View>
  );
}
