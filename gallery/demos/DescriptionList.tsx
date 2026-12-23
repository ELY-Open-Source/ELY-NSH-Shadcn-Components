import { View } from "nsh";
import { DescriptionList } from "ely/shadcn";
import { copy } from "../copy/data";
import { Section } from "../section";

const TERMS = copy.desclist.terms.split(" | ");
const DETAILS = copy.desclist.details.split(" | ");

/** 0148 DescriptionList: the details of one thing, in rows or in cells. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-10">
          <View class="w-full max-w-lg">
            <DescriptionList title={copy.desclist.title} terms={TERMS} details={DETAILS} />
          </View>
          <DescriptionList title={copy.desclist.title} terms={TERMS} details={DETAILS} variant="cells" />
        </View>
      </Section>
    </View>
  );
}
