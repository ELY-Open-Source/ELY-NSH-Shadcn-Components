import { signal, View } from "nsh";
import { Button, StepIndicator } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/links";
import { Section } from "../section";

const STEPS = copy.steps.items.split(" | ");

/** 0118 StepIndicator: the vermilion fill draws to the current stop, which pulses; done stops fill ink. */
export function Demo() {
  const at = signal(1);
  const steps = (variant?: "numbered", size?: "small" | "large") => (
    <StepIndicator
      items={STEPS}
      value={at()}
      stepLabel={copy.steps.a11y}
      complete={copy.steps.complete}
      current={copy.steps.current}
      upcoming={copy.steps.upcoming}
      variant={variant}
      size={size}
    />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {steps()}
          {steps("numbered")}
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          {steps(undefined, "small")}
          {steps(undefined, "large")}
        </View>
      </Section>
      <HStack>
        <Button label={copy.steps.back} variant="quiet" onPress={() => at.set(Math.max(0, at() - 1))} />
        <Button label={copy.steps.next} variant="primary" onPress={() => at.set(Math.min(STEPS.length, at() + 1))} />
      </HStack>
    </View>
  );
}
