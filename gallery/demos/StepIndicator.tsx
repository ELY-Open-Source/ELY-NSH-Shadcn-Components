import { signal, View } from "nsh";
import { Button, StepIndicator, type StepIndicatorProps } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/links";
import { Section } from "../section";

const STEPS = copy.steps.items.split(" | ");

/** 0118 StepIndicator: a check for each step done, the line drawing on to the next. */
export function Demo() {
  const at = signal(2);
  const steps = (props?: Partial<StepIndicatorProps>) => (
    <StepIndicator items={STEPS} value={at()} stepLabel={copy.steps.a11y} complete={copy.steps.complete} current={copy.steps.current} upcoming={copy.steps.upcoming} {...props} />
  );
  return (
    <View class="w-full max-w-xl gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-8">
          {steps()}
          {steps({ variant: "numbered" })}
          <HStack>
            <Button label={copy.steps.back} variant="outline" disabled={at() === 0} onPress={() => at.set(at() - 1)} />
            <Button label={copy.steps.next} disabled={at() === STEPS.length} onPress={() => at.set(at() + 1)} />
          </HStack>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-8">
          {steps({ size: "small" })}
          {steps({ size: "large" })}
        </View>
      </Section>
    </View>
  );
}
