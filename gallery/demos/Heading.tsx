import { View } from "nsh";
import { Heading } from "ely/shadcn";
import { copy } from "../copy/typography";
import { Section } from "../section";

/** 0060 Heading: a numbered section title whose rule draws out, a page title over a heavy rule, a dot-matrix mark. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <Heading text={copy.heading.section} index={copy.heading.index} />
          <Heading text={copy.heading.title} index={copy.heading.index} variant="title" />
          <Heading text={copy.heading.display} index={copy.heading.index} variant="display" />
        </View>
      </Section>
    </View>
  );
}
