import { View } from "nsh";
import { SteppedKnob } from "ely/shadcn";
import { copy } from "../copy/controls";
import { Section } from "../section";

const k = copy.steppedknob;
const POSITIONS = k.positions.split(" | ");

/** 0303 SteppedKnob: the pointer clicks from legend to legend; press a legend to jump there. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <SteppedKnob label={k.label} positions={POSITIONS} />
          <SteppedKnob label={k.label} positions={POSITIONS} value={2} variant="inverse" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <SteppedKnob label={k.label} positions={POSITIONS} size="small" />
          <SteppedKnob label={k.label} positions={POSITIONS} size="large" />
        </View>
      </Section>
    </View>
  );
}
