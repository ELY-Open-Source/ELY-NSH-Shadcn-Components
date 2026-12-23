import { View } from "nsh";
import { FormSection, Slider } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

const TITLES = copy.formsection.titles.split(" | ");
const NOTES = copy.formsection.descriptions.split(" | ");

/** 0124 FormSection: the chevron turns and the body drops in; the card header turns ink while open. */
export function Demo() {
  const section = (i: number, variant?: "card") => (
    <FormSection title={TITLES[i]} description={NOTES[i]} index={`0${i + 1}`} expanded={i === 0} expand={copy.formsection.expand_a11y} collapse={copy.formsection.collapse_a11y} variant={variant}>
      <Slider label={TITLES[i]} />
    </FormSection>
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-2">{TITLES.map((_, i) => section(i))}</View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="gap-2">{TITLES.map((_, i) => section(i, "card"))}</View>
      </Section>
    </View>
  );
}
