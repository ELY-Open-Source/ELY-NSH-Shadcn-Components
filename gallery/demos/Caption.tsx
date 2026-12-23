import { View } from "nsh";
import { Caption } from "ely/shadcn";
import { copy } from "../copy/typography";
import { Section } from "../section";

/** 0062 Caption: a figure number under a hairline, or a callout leader before a note. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6 w-full max-w-96">
          <Caption text={copy.caption.text} index={copy.caption.index} />
          <Caption text={copy.caption.text} index={copy.caption.index} variant="note" />
        </View>
      </Section>
    </View>
  );
}
