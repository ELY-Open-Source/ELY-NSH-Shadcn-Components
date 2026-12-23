import { Text, View } from "nsh";
import { DevicePanel, Knob, SilkscreenLabel } from "ely/shadcn";
import { copy } from "../copy/panels";
import { copy as sequencing } from "../copy/sequencing";
import { Section } from "../section";

const s = copy.device;
const { looks } = sequencing;
const LABELS = [s.model, s.serial, s.power_a11y, s.standby];
const LEGENDS = copy.silk.legends.split(" | ");

/** A knob over its name. */
function Dial(props: { label: string; value: number }) {
  return (
    <View class="items-center gap-1">
      <Knob label={props.label} value={props.value} size="small" />
      <Text class="text-sm font-medium text-foreground">{props.label}</Text>
    </View>
  );
}

/** Two groups of controls, each under its name. */
function Controls() {
  return (
    <View class="flex-row flex-wrap gap-8">
      <View class="gap-4">
        <SilkscreenLabel text={LEGENDS[1]} variant="bracket" />
        <View class="flex-row gap-4">
          <Dial label={copy.knob.cutoff} value={0.6} />
          <Dial label={copy.knob.reso} value={0.3} />
        </View>
      </View>
      <View class="gap-4">
        <SilkscreenLabel text={LEGENDS[2]} variant="bracket" />
        <Dial label={copy.knob.gain} value={0.5} />
      </View>
    </View>
  );
}

/** 0353 DevicePanel: the power button dims the controls and says the device stands by. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={looks.default}>
        <DevicePanel label={s.label} value={4107} labels={LABELS}><Controls /></DevicePanel>
      </Section>
      <Section title={looks.plain}>
        <DevicePanel label={s.label} value={4108} labels={LABELS} variant="plain"><Controls /></DevicePanel>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <DevicePanel label={s.label} value={4109} labels={LABELS} size="small"><Controls /></DevicePanel>
          <DevicePanel label={s.label} value={4110} labels={LABELS} size="large"><Controls /></DevicePanel>
        </View>
      </Section>
    </View>
  );
}
