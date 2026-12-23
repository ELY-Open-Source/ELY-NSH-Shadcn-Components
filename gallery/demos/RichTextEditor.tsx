import { View } from "nsh";
import { RichTextEditor } from "ely/shadcn";
import { copy } from "../copy/editors";
import { Section } from "../section";

const r = copy.richtext;

/** 0255 RichTextEditor: a pressed key keeps its underline lit while the caret sits in styled text; the margin rule rises on focus. */
export function Demo() {
  const editor = (variant?: "floating") => (
    <RichTextEditor label={r.label} value={r.sample} placeholder={r.placeholder} tools={r.tools.split(" | ")} names={r.tools_a11y.split(" | ")} count={r.count} variant={variant} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {editor()}
          {editor("floating")}
        </View>
      </Section>
    </View>
  );
}
