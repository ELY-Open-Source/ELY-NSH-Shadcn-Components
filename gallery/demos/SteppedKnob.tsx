import { View } from "nsh";
import { SteppedKnob } from "ely/shadcn";
import { copy } from "../copy/controls";
import { Section } from "../section";

const k = copy.steppedknob;
const WAVES = k.positions.split(" | ");

/** 0303 SteppedKnob: turn it from name to name, or press a name to jump there. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-12">
          <SteppedKnob label={k.label} positions={WAVES} value={1} />
          <SteppedKnob label={k.label} positions={WAVES} value={3} variant="filled" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-end gap-12">
          <SteppedKnob label={k.label} positions={WAVES} value={2} size="small" />
          <SteppedKnob label={k.label} positions={WAVES} value={2} />
          <SteppedKnob label={k.label} positions={WAVES} value={2} size="large" />
        </View>
      </Section>
    </View>
  );
}
