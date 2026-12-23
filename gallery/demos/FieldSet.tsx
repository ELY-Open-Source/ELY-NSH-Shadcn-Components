import { signal, View } from "nsh";
import { FieldSet, Switch, TextField } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

const ITEMS = copy.fieldset.items.split(" | ");

/** 0123 FieldSet: locking hatches the fields over from the left. */
export function Demo() {
  const locked = signal(false);
  const fields = () => (
    <View class="gap-3">
      {ITEMS.map((label) => <TextField label={label} size="small" />)}
    </View>
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <FieldSet legend={copy.fieldset.legend} note={locked() ? copy.fieldset.note : ""} disabled={locked()}>{fields()}</FieldSet>
          <FieldSet legend={copy.fieldset.legend} variant="rail">{fields()}</FieldSet>
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <Switch label={copy.fieldset.legend} checked={locked()} onChange={({ value }) => locked.set(value)} />
      </Section>
    </View>
  );
}
