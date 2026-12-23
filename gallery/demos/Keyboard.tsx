import { View } from "nsh";
import { Keyboard } from "ely/shadcn";
import { copy } from "../copy/sequencing";
import { Section } from "../section";

const k = copy.keyboard;
const LABELS = [k.octave, k.down_a11y, k.up_a11y, k.sustain];

/** 0333 Keyboard: held keys sink and light; hold keeps released notes; an octave shift slides the keys in. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <Keyboard label={k.label} labels={LABELS} />
          <Keyboard label={k.label} value={3} labels={LABELS} variant="ink" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <Keyboard label={k.label} labels={LABELS} size="small" />
          <Keyboard label={k.label} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
