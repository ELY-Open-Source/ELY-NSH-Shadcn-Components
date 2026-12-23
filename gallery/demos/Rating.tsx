import { View } from "nsh";
import { Rating } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/numeric";
import { Section } from "../section";

/** 0054 Rating: pads light one after another up to the chosen step and the readout follows; the bars look rises like a signal meter. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <HStack>
          <Rating label={copy.rating.label} value={3} step={copy.rating.star} format={copy.rating.value} />
          <Rating label={copy.rating.label} value={4} step={copy.rating.star} format={copy.rating.value} variant="bars" />
        </HStack>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <Rating label={copy.rating.label} value={2} step={copy.rating.star} size="small" />
          <Rating label={copy.rating.label} value={2} step={copy.rating.star} size="large" />
        </HStack>
      </Section>
      <Section title={copy.sections.states}>
        <Rating label={copy.rating.label} value={3} step={copy.rating.star} format={copy.rating.value} disabled />
      </Section>
    </View>
  );
}
