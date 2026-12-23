import { View } from "nsh";
import { InlineConfirm } from "ely/shadcn";
import { copy, fill } from "../copy/overlays";
import { Section } from "../section";

const PRESET = "DRUM BUS";

/** 0197 InlineConfirm: the question slides in where the key stood; confirming stamps a check beside the done line. */
export function Demo() {
  const confirm = (variant?: "plain", size?: "small" | "large") => (
    <InlineConfirm action={copy.inlineconfirm.action} prompt={fill(copy.inlineconfirm.prompt, { name: PRESET })} confirm={copy.inlineconfirm.confirm} cancel={copy.inlineconfirm.cancel} done={copy.inlineconfirm.done} variant={variant} size={size} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          {confirm()}
          {confirm("plain")}
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          {confirm(undefined, "small")}
          {confirm(undefined, "large")}
        </View>
      </Section>
    </View>
  );
}
