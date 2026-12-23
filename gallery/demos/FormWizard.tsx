import { signal, View } from "nsh";
import { FormWizard, TextField } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

const STEPS = copy.wizard.steps.split(" | ");
const FIELDS = copy.wizard.fields.split(" | ");
const VALUES = ["acme/web", "acme-web", "main"];

/** 0125 FormWizard: the app shows the fields of the step it is told of. */
export function Demo() {
  const wizard = (variant?: "numbered") => {
    const at = signal(variant ? 1 : 0);
    return (
      <View class="rounded-xl border border-border p-6">
        <FormWizard
          steps={STEPS}
          value={at()}
          next={copy.wizard.next}
          back={copy.wizard.back}
          finish={copy.wizard.finish}
          stepLabel={copy.wizard.step_a11y}
          variant={variant}
          onChange={({ index }) => at.set(index)}
          onFinish={() => at.set(0)}
        >
          <TextField label={FIELDS[at()]} value={VALUES[at()]} />
        </FormWizard>
      </View>
    );
  };
  return (
    <View class="w-full max-w-xl gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-8">
          {wizard()}
          {wizard("numbered")}
        </View>
      </Section>
    </View>
  );
}
