import { View } from "nsh";
import { CodeEditor } from "ely/shadcn";
import { copy } from "../copy/editors";
import { Section } from "../section";

const c = copy.codeeditor;
const LABELS = [c.position, c.language, c.copy_a11y, c.copied];

/** 0257 CodeEditor: an edit pops a dot beside the file name; the caret readout follows the caret; a copy stamps COPIED. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <CodeEditor label={c.label} value={c.sample} filename={c.filename} labels={LABELS} />
          <CodeEditor label={c.label} value={c.sample} filename={c.filename} labels={LABELS} variant="bare" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <CodeEditor label={c.label} value={c.sample} filename={c.filename} labels={LABELS} size="small" />
      </Section>
    </View>
  );
}
