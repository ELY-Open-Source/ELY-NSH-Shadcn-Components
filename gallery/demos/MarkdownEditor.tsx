import { View } from "nsh";
import { MarkdownEditor } from "ely/shadcn";
import { copy } from "../copy/editors";
import { Section } from "../section";

const m = copy.markdown;
const LABELS = [m.edit, m.preview, m.split, m.count];

/** 0256 MarkdownEditor: the preview slides in beside the source; the seam flashes as you type. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <MarkdownEditor label={m.label} value={m.sample} labels={LABELS} />
          <MarkdownEditor label={m.label} value={m.sample} labels={LABELS} variant="tabs" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <MarkdownEditor label={m.label} value={m.sample} labels={LABELS} variant="tabs" size="small" />
      </Section>
    </View>
  );
}
