import { View } from "nsh";
import { RadioGroup } from "ely/shadcn";
import { copy } from "../copy/selection";
import { Section } from "../section";

const LEVELS = copy.radio.items.split(" | ");
const HINTS = copy.radio.hints.split(" | ");
const PLANS = copy.card.titles.split(" | ");
const BODIES = copy.card.bodies.split(" | ");
const PRICES = copy.card.meta.split(" | ");

/** 0031 RadioGroup, with 0032 RadioCard as its card variant. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-8">
          <RadioGroup label={copy.radio.label} items={LEVELS} hints={HINTS} />
          <RadioGroup label={copy.card.label} items={PLANS} hints={BODIES} meta={PRICES} value={1} variant="card" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap gap-x-16 gap-y-8">
          <View class="w-40">
            <RadioGroup label={copy.size.small} items={LEVELS} size="small" />
          </View>
          <View class="w-40">
            <RadioGroup label={copy.size.default} items={LEVELS} />
          </View>
          <View class="w-40">
            <RadioGroup label={copy.size.large} items={LEVELS} size="large" />
          </View>
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <RadioGroup label={copy.radio.label} items={LEVELS} value={1} disabled />
      </Section>
    </View>
  );
}
