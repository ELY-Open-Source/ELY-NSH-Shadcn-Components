import { View } from "nsh";
import { TransportKey } from "ely/shadcn";
import { copy } from "../copy/controls";
import { Section } from "../section";

const t = copy.transport;
const LABELS = [t.play, t.pause, t.stop, t.record, t.rewind, t.forward, t.loop, t.armed_a11y];

/** 0315 TransportKey: play lights while running, armed record blinks and loop latches. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <TransportKey labels={LABELS} />
          <TransportKey labels={LABELS} playing variant="strip" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <TransportKey labels={LABELS} size="small" />
          <TransportKey labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
