import { View } from "nsh";
import { Highlight } from "ely/shadcn";
import { copy } from "../copy/typography";
import { Section } from "../section";

/** 0069 Highlight: every match marked by a vermilion block or a heavy underline. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4 w-80">
          <Highlight text={copy.highlight.text} query={copy.highlight.query} />
          <Highlight text={copy.highlight.text} query={copy.highlight.query} variant="underline" />
        </View>
      </Section>
    </View>
  );
}
