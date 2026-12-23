import { View } from "nsh";
import { RichTextEditor } from "ely/shadcn";
import { copy } from "../copy/editors";
import { Section } from "../section";

const { label, placeholder, sample, count } = copy.richtext;
const NAMES = copy.richtext.names.split(" | ");

/** 0255 RichTextEditor: format buttons over the page, or floating at its foot. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <View class="w-full max-w-xl">
          <RichTextEditor label={label} value={sample} placeholder={placeholder} names={NAMES} count={count} />
        </View>
      </Section>
      <Section title={copy.looks.floating}>
        <View class="w-full max-w-xl">
          <RichTextEditor label={label} placeholder={placeholder} names={NAMES} count={count} variant="floating" />
        </View>
      </Section>
    </View>
  );
}
