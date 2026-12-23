import { View } from "nsh";
import { Keyboard } from "ely/shadcn";
import { copy } from "../copy/sequencing";
import { Section } from "../section";

const k = copy.keyboard;
const LABELS = [k.octave, k.down_a11y, k.up_a11y, k.sustain];

/** 0333 Keyboard: a key sounds while it is held, sustain holds it on; the buttons move the keys by an octave. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <Keyboard label={k.label} labels={LABELS} />
      </Section>
      <Section title={copy.looks.named}>
        <Keyboard label={k.label} labels={LABELS} value={3} variant="named" />
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <Keyboard label={k.label} labels={LABELS} size="small" />
          <Keyboard label={k.label} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
