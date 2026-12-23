import { View } from "nsh";
import { BatteryGauge } from "ely/shadcn";
import { copy } from "../copy/displays";
import { Section } from "../section";

const g = copy.battery;
const LABELS = [g.charging, g.low, g.readout];

/** 0327 BatteryGauge: the cell that fills next breathes while it charges; a sign and a word say when it runs low. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-10">
          <BatteryGauge label={g.label} value={0.8} labels={LABELS} />
          <BatteryGauge label={g.label} value={0.55} labels={LABELS} variant="bar" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="flex-row flex-wrap gap-10">
          <BatteryGauge label={g.label} value={0.45} labels={LABELS} charging />
          <BatteryGauge label={g.label} value={0.12} labels={LABELS} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-center gap-10">
          <BatteryGauge label={g.label} value={0.6} labels={LABELS} size="small" />
          <BatteryGauge label={g.label} value={0.6} labels={LABELS} />
          <BatteryGauge label={g.label} value={0.6} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
