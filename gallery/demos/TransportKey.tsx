import { View } from "nsh";
import { TransportKey } from "ely/shadcn";
import { copy } from "../copy/controls";
import { Section } from "../section";

const t = copy.transport;
const LABELS = [t.play, t.pause, t.stop, t.record, t.rewind, t.forward, t.loop, t.armed_a11y];

/** 0315 TransportKey: with the focus on a button, P plays or pauses, R arms record and L turns loop on. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-8">
          <TransportKey labels={LABELS} playing />
          <TransportKey labels={LABELS} variant="strip" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-8">
          <TransportKey labels={LABELS} size="small" />
          <TransportKey labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
