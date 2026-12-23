import { View } from "nsh";
import { DevicePanel, Knob, SilkscreenLabel } from "ely/shadcn";
import { copy } from "../copy/panels";
import { Section } from "../section";

const s = copy.device;
const LABELS = [s.model, s.serial, s.power_a11y, s.standby];
const LEGENDS = copy.silk.legends.split(" | ");

/** The controls on the demo face. */
function Face() {
  return (
    <View class="gap-3">
      <SilkscreenLabel text={LEGENDS[1]} variant="bracket" />
      <View class="flex-row flex-wrap gap-4">
        <Knob label={copy.knob.cutoff} value={0.6} size="small" />
        <Knob label={copy.knob.reso} value={0.3} size="small" />
        <Knob label={copy.knob.gain} value={0.5} size="small" />
      </View>
    </View>
  );
}

/** 0353 DevicePanel: power off fades a hatch over the face; power on runs a boot scan down it. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <DevicePanel label={s.label} value={4107} labels={LABELS}><Face /></DevicePanel>
          <DevicePanel label={s.label} value={4108} labels={LABELS} variant="ink"><Face /></DevicePanel>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <DevicePanel label={s.label} value={4109} labels={LABELS} size="small"><Face /></DevicePanel>
          <DevicePanel label={s.label} value={4110} labels={LABELS} size="large"><Face /></DevicePanel>
        </View>
      </Section>
    </View>
  );
}
