import { View } from "nsh";
import { BatteryGauge } from "ely/shadcn";
import { copy } from "../copy/displays";
import { Section } from "../section";

const g = copy.battery;
const LABELS = [g.charging, g.low, g.readout];

/** 0327 BatteryGauge: cells light with the charge; a chase sweeps while charging; the last cell blinks when low. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <BatteryGauge label={g.label} value={0.8} labels={LABELS} />
          <BatteryGauge label={g.label} value={0.55} labels={LABELS} variant="bar" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="gap-4">
          <BatteryGauge label={g.label} value={0.4} charging labels={LABELS} />
          <BatteryGauge label={g.label} value={0.12} labels={LABELS} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <BatteryGauge label={g.label} value={0.6} labels={LABELS} size="small" />
          <BatteryGauge label={g.label} value={0.6} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
