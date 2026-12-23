import { Text, View } from "nsh";
import { CopyButton, FormField, SearchField } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

/** A value to copy, for the fields below. */
function Value(props: { text: string; copyLabel: string; wrong?: boolean }) {
  return (
    <View class={`h-9 flex-row items-center justify-between gap-2 rounded-md border pl-3 ${props.wrong ? "border-destructive" : "border-input"}`}>
      <Text class="flex-1 truncate font-mono text-sm text-foreground">{props.text}</Text>
      <CopyButton value={props.text} label={props.copyLabel} variant="ghost" size="small" />
    </View>
  );
}

/** 0122 FormField: a label and help around controls that have none of their own. */
export function Demo() {
  return (
    <View class="w-full max-w-xl gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <FormField label={copy.formfield.repo_label} hint={copy.formfield.repo_hint} required>
            <SearchField label={copy.formfield.repo_label} placeholder={copy.formfield.repo_placeholder} clear={copy.formfield.repo_clear_a11y} />
          </FormField>
          <FormField label={copy.formfield.id_label} hint={copy.formfield.id_hint} variant="inline">
            <Value text="prj_8fKq2nVxR7" copyLabel={copy.formfield.id_copy_a11y} />
          </FormField>
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <FormField label={copy.formfield.hook_label} marker={copy.formfield.optional} error={copy.formfield.hook_error}>
          <Value text="https://api.acme.dev/hooks/7hQ2mZ" copyLabel={copy.formfield.hook_copy_a11y} wrong />
        </FormField>
      </Section>
    </View>
  );
}
