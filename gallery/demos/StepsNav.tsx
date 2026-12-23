import { signal, View } from "nsh";
import { StepsNav } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const STEPS = copy.stepsnav.steps.split(" | ");
const ABOUT = copy.stepsnav.descriptions.split(" | ");

/** 0172 StepsNav: down a column or in a row; a press on a finished step goes back to it. */
export function Demo() {
  const at = signal(2);
  const steps = (variant?: "row") => (
    <StepsNav
      label={copy.stepsnav.label}
      steps={STEPS}
      descriptions={ABOUT}
      current={at()}
      step={copy.stepsnav.step_a11y}
      done={copy.stepsnav.done_a11y}
      variant={variant}
      onChange={({ index }) => at.set(index)}
    />
  );
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <View class="w-full max-w-sm">{steps()}</View>
      </Section>
      <Section title={copy.looks.row}>
        <View class="w-full max-w-xl">{steps("row")}</View>
      </Section>
    </View>
  );
}
