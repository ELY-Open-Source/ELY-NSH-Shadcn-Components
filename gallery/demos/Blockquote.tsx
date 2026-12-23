import { View } from "nsh";
import { Blockquote } from "ely/shadcn";
import { copy, fill } from "../copy/typography";
import { Section } from "../section";

/** 0067 Blockquote: a customer's words in a page, or a statement set large on its own. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-lg gap-8">
          <Blockquote text={copy.blockquote.text} cite={fill(copy.blockquote.cite, { name: "Priya Raman" })} />
          <Blockquote text={copy.blockquote.pull} variant="large" />
        </View>
      </Section>
    </View>
  );
}
