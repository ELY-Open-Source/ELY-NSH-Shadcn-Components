import { View } from "nsh";
import { Blockquote } from "ely/shadcn";
import { copy } from "../copy/typography";
import { Section } from "../section";

/** 0067 Blockquote: the vermilion rail grows down, or the two-block mark scales in. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6 w-full max-w-96">
          <Blockquote text={copy.blockquote.text} cite={copy.blockquote.cite} />
          <Blockquote text={copy.blockquote.text} cite={copy.blockquote.cite} variant="mark" />
        </View>
      </Section>
    </View>
  );
}
