import { signal, View } from "nsh";
import { StepsNav } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const STEPS = copy.stepsnav.steps.split(" | ");
const ABOUT = copy.stepsnav.descriptions.split(" | ");

/** 0172 StepsNav: finished steps fill ink with a check; going back draws the track in again. */
export function Demo() {
  const at = signal(3);
  const path = (variant?: "row") => (
    <StepsNav label={copy.stepsnav.label} steps={STEPS} descriptions={ABOUT} current={at()} step={copy.stepsnav.step_a11y} done={copy.stepsnav.done_a11y} variant={variant} onChange={({ index }) => at.set(index)} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <View class="w-full max-w-96">{path()}</View>
          {path("row")}
        </View>
      </Section>
    </View>
  );
}
