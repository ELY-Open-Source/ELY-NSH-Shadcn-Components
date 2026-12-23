import { View } from "nsh";
import { JsonViewer } from "ely/shadcn";
import { copy } from "../copy/data";
import { Section } from "../section";

/** 0160 JsonViewer: nodes fold under their chevron; the copy key takes the whole document. */
export function Demo() {
  const viewer = (variant?: "text") => (
    <JsonViewer label={copy.json.label} source={copy.json.sample} expand={copy.json.expand_a11y} collapse={copy.json.collapse_a11y} copy={copy.json.copy} copied={copy.json.copied} variant={variant} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {viewer()}
          {viewer("text")}
        </View>
      </Section>
    </View>
  );
}
