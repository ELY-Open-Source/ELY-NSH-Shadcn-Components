import { View } from "nsh";
import { FieldSet, TextField } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

const LABELS = copy.fieldset.items.split(" | ");
const COMMANDS = ["npm install", "npm run build", "dist"];

/** 0123 FieldSet: one heading over the fields of a topic. */
export function Demo() {
  const fields = () => (
    <View class="gap-6">
      {LABELS.map((label, i) => (
        <TextField label={label} value={COMMANDS[i]} />
      ))}
    </View>
  );
  return (
    <View class="w-full max-w-xl gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-10">
          <FieldSet legend={copy.fieldset.legend} note={copy.fieldset.note}>
            {fields()}
          </FieldSet>
          <FieldSet legend={copy.fieldset.legend} note={copy.fieldset.note} variant="card">
            {fields()}
          </FieldSet>
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <FieldSet legend={copy.fieldset.legend} note={copy.fieldset.locked_note} variant="card" disabled>
          {fields()}
        </FieldSet>
      </Section>
    </View>
  );
}
