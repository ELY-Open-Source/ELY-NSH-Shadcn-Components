import { View } from "nsh";
import { RadioGroup } from "ely/shadcn";
import { copy } from "../copy/selection";
import { Section } from "../section";

const SLOPES = copy.radio.items.split(" | ");
const HINTS = copy.radio.hints.split(" | ");
const TITLES = copy.card.titles.split(" | ");
const BODIES = copy.card.bodies.split(" | ");
const META = copy.card.meta.split(" | ");

/** 0031 RadioGroup: one slope of three; RadioCard (0032) frames each mode as a card. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <RadioGroup label={copy.radio.label} items={SLOPES} hints={HINTS} value={1} />
          <RadioGroup label={copy.card.label} items={TITLES} hints={BODIES} meta={META} variant="card" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <RadioGroup label={copy.radio.label} items={SLOPES} size="small" />
          <RadioGroup label={copy.radio.label} items={SLOPES} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <RadioGroup label={copy.radio.label} items={SLOPES} hints={HINTS} value={2} disabled />
      </Section>
    </View>
  );
}
