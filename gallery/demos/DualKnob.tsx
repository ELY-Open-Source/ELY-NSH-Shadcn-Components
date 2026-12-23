import { View } from "nsh";
import { DualKnob } from "ely/shadcn";
import { copy } from "../copy/controls";
import { Section } from "../section";

const d = copy.dualknob;
const LABELS = [d.outer, d.inner, d.readout];

/** 0304 DualKnob: the ring and the cap on it turn apart, each with its own value. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-12">
          <DualKnob labels={LABELS} outer={0.7} inner={0.35} />
          <DualKnob labels={LABELS} outer={0.4} inner={0.8} variant="filled" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-end gap-12">
          <DualKnob labels={LABELS} outer={0.5} inner={0.5} size="small" />
          <DualKnob labels={LABELS} outer={0.5} inner={0.5} />
          <DualKnob labels={LABELS} outer={0.5} inner={0.5} size="large" />
        </View>
      </Section>
    </View>
  );
}
