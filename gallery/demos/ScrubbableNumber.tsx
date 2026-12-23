import { View } from "nsh";
import { ScrubbableNumber } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/numeric";
import { Section } from "../section";

const CENTS = { min: -100, max: 100, step: 1 };

/** 0058 ScrubbableNumber: a sideways drag scrubs the readout while the ruler slides under the caret. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <ScrubbableNumber label={copy.scrub.label} hint={copy.scrub.hint} value={12} range={CENTS} format={copy.scrub.value} />
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <ScrubbableNumber label={copy.scrub.label} value={-4} range={CENTS} format={copy.scrub.value} size="small" />
          <ScrubbableNumber label={copy.scrub.label} value={-4} range={CENTS} format={copy.scrub.value} size="large" />
        </HStack>
      </Section>
      <Section title={copy.sections.states}>
        <ScrubbableNumber label={copy.scrub.label} value={0} range={CENTS} format={copy.scrub.value} disabled />
      </Section>
    </View>
  );
}
