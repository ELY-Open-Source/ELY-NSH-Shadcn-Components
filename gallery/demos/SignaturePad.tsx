import { View } from "nsh";
import { SignaturePad } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

/** 0138 SignaturePad: the stroke in progress draws vermilion and settles to ink as the finger lifts. */
export function Demo() {
  const pad = (variant?: "grid", size?: "small" | "large") => (
    <SignaturePad label={copy.signature.label} prompt={copy.signature.prompt} clear={copy.signature.clear} undo={copy.signature.undo} signed={copy.signature.signed} baseline={copy.signature.baseline} variant={variant} size={size} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {pad()}
          {pad("grid")}
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          {pad(undefined, "small")}
          {pad("grid", "large")}
        </View>
      </Section>
    </View>
  );
}
