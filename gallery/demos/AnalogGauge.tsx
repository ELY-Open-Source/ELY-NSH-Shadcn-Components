import { cleanup, signal, View } from "nsh";
import { AnalogGauge } from "ely/shadcn";
import { copy } from "../copy/displays";
import { Section } from "../section";

const g = copy.analoggauge;
const LABELS = [g.unit, g.low, g.high];

/** 0324 AnalogGauge: the needle swings past the new reading and settles over the mirror band. */
export function Demo() {
  const level = signal(46 + Math.random() * 4);
  const timer = setInterval(() => level.set(46 + Math.random() * 4), 1600);
  cleanup(() => clearInterval(timer));
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <AnalogGauge label={g.label} value={level()} max={50} labels={LABELS} />
          <AnalogGauge label={g.label} value={level()} max={50} labels={LABELS} variant="ink" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <AnalogGauge label={g.label} value={level()} max={50} labels={LABELS} size="small" />
          <AnalogGauge label={g.label} value={level()} max={50} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
