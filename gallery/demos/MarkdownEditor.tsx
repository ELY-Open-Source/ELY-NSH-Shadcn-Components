import { View } from "nsh";
import { MarkdownEditor } from "ely/shadcn";
import { copy } from "../copy/editors";
import { Section } from "../section";

const { label, sample } = copy.markdown;
const LABELS = [copy.markdown.edit, copy.markdown.preview, copy.markdown.split, copy.markdown.count];

/** 0256 MarkdownEditor: the source beside its rendering, or one at a time by tabs. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <MarkdownEditor label={label} value={sample} labels={LABELS} size="small" />
      </Section>
      <Section title={copy.looks.tabs}>
        <View class="w-full max-w-xl">
          <MarkdownEditor label={label} value={sample} labels={LABELS} variant="tabs" />
        </View>
      </Section>
    </View>
  );
}
