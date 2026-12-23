import { View } from "nsh";
import { ScrubbableNumber } from "ely/shadcn";
import { copy } from "../copy/numeric";
import { Section } from "../section";

const SECONDS = { min: 0, max: 160, step: 5 };

/** 0058 ScrubbableNumber: a sideways drag changes the number while the ruler slides under its mark. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <ScrubbableNumber label={copy.scrub.label} hint={copy.scrub.hint} value={60} range={SECONDS} format={copy.scrub.value} />
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <ScrubbableNumber label={copy.size.small} value={60} range={SECONDS} format={copy.scrub.value} size="small" />
          <ScrubbableNumber label={copy.size.large} value={60} range={SECONDS} format={copy.scrub.value} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <ScrubbableNumber label={copy.scrub.label} value={60} range={SECONDS} format={copy.scrub.value} disabled />
      </Section>
    </View>
  );
}
