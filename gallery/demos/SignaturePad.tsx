import { View } from "nsh";
import { SignaturePad, type SignaturePadProps } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

/** 0138 SignaturePad: draw on it. */
export function Demo() {
  const pad = (props?: Partial<SignaturePadProps>) => (
    <SignaturePad label={copy.signature.label} prompt={copy.signature.prompt} clear={copy.signature.clear} undo={copy.signature.undo} signed={copy.signature.signed} baseline={copy.signature.baseline} {...props} />
  );
  return (
    <View class="w-full max-w-lg gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {pad()}
          {pad({ variant: "muted" })}
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          {pad({ size: "small" })}
          {pad({ size: "large" })}
        </View>
      </Section>
    </View>
  );
}
