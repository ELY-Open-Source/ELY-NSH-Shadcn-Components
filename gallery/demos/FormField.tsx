import { View } from "nsh";
import { FormField, Slider, TextField } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

/** 0122 FormField: an error drops in under a vermilion rail; inline fields fold over on narrow screens. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <FormField label={copy.formfield.label} hint={copy.formfield.hint} marker={copy.formfield.required} required>
            <TextField label={copy.formfield.label} />
          </FormField>
          <FormField label={copy.formfield.label} hint={copy.formfield.hint} marker={copy.formfield.optional} variant="inline">
            <Slider label={copy.formfield.label} />
          </FormField>
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <FormField label={copy.formfield.label} hint={copy.formfield.hint} error={copy.formfield.error} marker={copy.formfield.required} required>
          <TextField label={copy.formfield.label} invalid />
        </FormField>
      </Section>
    </View>
  );
}
