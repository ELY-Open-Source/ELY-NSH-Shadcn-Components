import { View } from "nsh";
import { EmojiPicker } from "ely/shadcn";
import { copy } from "../copy/editors";
import { Section } from "../section";

const e = copy.emoji;
const GROUPS = e.categories.split(" | ");
const LABELS = [e.empty, e.skin_a11y, e.hint];

/** 0259 EmojiPicker: tabs for the groups over a grid to search, the picks kept as recent ones. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <EmojiPicker label={e.label} placeholder={e.search_placeholder} groups={GROUPS} labels={LABELS} />
      </Section>
      <Section title={copy.looks.compact}>
        <EmojiPicker label={e.label} placeholder={e.search_placeholder} groups={GROUPS} labels={LABELS} variant="compact" />
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap gap-6">
          <View class="w-60">
            <EmojiPicker label={e.label} placeholder={e.search_placeholder} groups={GROUPS} labels={LABELS} variant="compact" size="small" />
          </View>
          <View class="w-full max-w-sm">
            <EmojiPicker label={e.label} placeholder={e.search_placeholder} groups={GROUPS} labels={LABELS} variant="compact" size="large" />
          </View>
        </View>
      </Section>
    </View>
  );
}
