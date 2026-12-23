import { type InputRef, View } from "nsh";
import { Input } from "nsh/base";
import { FormField, ValidationSummary } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

const ERRORS = copy.summary.items.split(" | ");
const FIELDS = copy.summary.fields.split(" | ");
const VALUES = ["Acme Web", "apps/www", ""];

/** 0126 ValidationSummary: press an error to go to its field. */
export function Demo() {
  const inputs: InputRef[] = [];
  const summary = (errors: string[], variant?: "banner") => (
    <ValidationSummary heading={copy.summary.heading} items={errors} fields={FIELDS} label={copy.summary.label} jump={copy.summary.jump_a11y} variant={variant} onJump={({ index }) => inputs[index]?.focus()} />
  );
  return (
    <View class="w-full max-w-xl gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-10">
          <View class="gap-6">
            {summary(ERRORS)}
            {FIELDS.map((label, i) => (
              <FormField label={label} error={ERRORS[i]}>
                <Input
                  ref={(input) => (inputs[i] = input)}
                  defaultValue={VALUES[i]}
                  accessibilityLabel={label}
                  class="h-11 rounded-md border border-destructive px-3 text-sm text-foreground focus:border-ring focus:ring-3 focus:ring-ring/50 sm:h-9"
                />
              </FormField>
            ))}
          </View>
          {summary(ERRORS.slice(0, 2), "banner")}
        </View>
      </Section>
    </View>
  );
}
