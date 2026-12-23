import { View } from "nsh";
import { Text } from "ely/shadcn";
import { copy } from "../copy/typography";
import { Section } from "../section";

/** 0059 Text: the opening line of a page, its body and a quiet aside. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-xl gap-4">
          <Text text={copy.text.lead} variant="lead" />
          <Text text={copy.text.body} />
          <Text text={copy.text.muted} variant="muted" />
        </View>
      </Section>
    </View>
  );
}
