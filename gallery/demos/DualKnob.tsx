import { View } from "nsh";
import { DualKnob } from "ely/shadcn";
import { copy } from "../copy/controls";
import { Section } from "../section";

const d = copy.dualknob;
const LABELS = [d.outer, d.inner, d.readout];

/** 0304 DualKnob: the outer ring and inner cap turn on one shaft, each with its own value. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <DualKnob labels={LABELS} outer={0.4} inner={0.6} />
          <DualKnob labels={LABELS} outer={0.7} inner={0.2} variant="inverse" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <DualKnob labels={LABELS} outer={0.5} inner={0.5} size="small" />
          <DualKnob labels={LABELS} outer={0.5} inner={0.5} size="large" />
        </View>
      </Section>
    </View>
  );
}
