import { View } from "nsh";
import { Heading } from "ely/shadcn";
import { copy } from "../copy/typography";
import { Section } from "../section";

/** 0060 Heading: the headline of a landing page, the title of a page and that of a section, each with a count if it has one. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <Heading text={copy.heading.display} variant="display" />
          <Heading text={copy.heading.title} index="128" variant="title" />
          <Heading text={copy.heading.section} index="3" />
        </View>
      </Section>
    </View>
  );
}
