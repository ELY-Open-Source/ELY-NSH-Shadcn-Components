import { View } from "nsh";
import { EmojiPicker } from "ely/shadcn";
import { copy } from "../copy/editors";
import { Section } from "../section";

const e = copy.emoji;
const LABELS = [e.empty, e.skin_a11y];

/** 0259 EmojiPicker: the tab of the group in view carries the vermilion rule; a chosen emoji jumps in the readout and lands first in RECENT. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <EmojiPicker label={e.label} placeholder={e.search_placeholder} groups={e.categories.split(" | ")} labels={LABELS} />
          <EmojiPicker label={e.label} placeholder={e.search_placeholder} groups={e.categories.split(" | ")} labels={LABELS} variant="compact" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <EmojiPicker label={e.label} placeholder={e.search_placeholder} groups={e.categories.split(" | ")} labels={LABELS} variant="compact" size="small" />
      </Section>
    </View>
  );
}
