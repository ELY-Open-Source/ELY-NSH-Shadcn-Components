import { View } from "nsh";
import { DescriptionList } from "ely/shadcn";
import { copy } from "../copy/data";
import { Section } from "../section";

const TERMS = copy.desclist.terms.split(" | ");
const DETAILS = copy.desclist.details.split(" | ");

/** 0148 DescriptionList: terms and details slide in one after another. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <DescriptionList title={copy.desclist.title} terms={TERMS} details={DETAILS} />
          <DescriptionList title={copy.desclist.title} terms={TERMS} details={DETAILS} variant="cells" />
        </View>
      </Section>
    </View>
  );
}
