import { cleanup, signal, View } from "nsh";
import { AnalogGauge } from "ely/shadcn";
import { copy } from "../copy/displays";
import { Section } from "../section";

const g = copy.analoggauge;
const LABELS = [g.unit, g.low, g.high];
const READINGS = [48.2, 46.9, 48.6, 24.1];

/** 0324 AnalogGauge: the needle swings past a new reading and settles on it. */
export function Demo() {
  const beat = signal(0);
  const timer = setInterval(() => beat.set((beat() + 1) % READINGS.length), 1800);
  cleanup(() => clearInterval(timer));
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-6">
          <AnalogGauge label={g.label} value={READINGS[beat()]} max={50} labels={LABELS} />
          <AnalogGauge label={g.label} value={READINGS[beat()]} max={50} labels={LABELS} variant="filled" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-end gap-6">
          <AnalogGauge label={g.label} value={12.5} max={50} labels={LABELS} size="small" />
          <AnalogGauge label={g.label} value={12.5} max={50} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
