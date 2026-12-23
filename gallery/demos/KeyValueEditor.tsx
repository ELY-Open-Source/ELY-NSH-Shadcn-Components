import { View } from "nsh";
import { KeyValueEditor } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

const PAIRS = copy.keyvalue.pairs.split(" | ");

/** 0136 KeyValueEditor: rows drop into place; a repeated key turns vermilion and shakes the note. */
export function Demo() {
  const editor = (pairs: string[], variant?: "ink") => (
    <KeyValueEditor title={copy.keyvalue.title} keyLabel={copy.keyvalue.key_label} valueLabel={copy.keyvalue.value_label} pairs={pairs} add={copy.keyvalue.add} remove={copy.keyvalue.remove_a11y} duplicate={copy.keyvalue.duplicate} variant={variant} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {editor(PAIRS)}
          {editor(PAIRS, "ink")}
        </View>
      </Section>
      <Section title={copy.sections.states}>{editor([...PAIRS, PAIRS[0]])}</Section>
    </View>
  );
}
