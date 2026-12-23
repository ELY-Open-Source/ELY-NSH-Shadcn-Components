import { signal, Text, View } from "nsh";
import { FormWizard, TextField } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

const STEPS = copy.wizard.steps.split(" | ");
const FIELDS = copy.wizard.fields.split(" | ");

/** 0125 FormWizard: the fields slide in from the side the step came from; the track fills to the current stop. */
export function Demo() {
  const at = signal(0);
  const done = signal(false);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <FormWizard steps={STEPS} value={at()} next={copy.wizard.next} back={copy.wizard.back} finish={copy.wizard.finish} stepLabel={copy.wizard.step_a11y} onChange={({ index }) => at.set(index)} onFinish={() => done.set(true)}>
          <TextField label={FIELDS[at()]} />
        </FormWizard>
      </Section>
      <Section title={copy.sections.states}>
        <FormWizard steps={STEPS} value={2} next={copy.wizard.next} back={copy.wizard.back} finish={copy.wizard.finish} stepLabel={copy.wizard.step_a11y} variant="numbered">
          <TextField label={FIELDS[2]} />
        </FormWizard>
      </Section>
      {done() ? <Text class="font-mono text-xs text-foreground">{copy.wizard.done}</Text> : null}
    </View>
  );
}
