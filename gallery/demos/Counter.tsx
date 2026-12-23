import { signal, View } from "nsh";
import { Button, Counter } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/feedback";
import { Section } from "../section";

/** 0086 Counter: a changed digit rolls in its cell and the frame flashes. */
export function Demo() {
  const n = signal(128);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4 items-start">
          <HStack>
            <Counter label={copy.counter.label} value={n()} />
            <Counter label={copy.counter.label} value={n()} variant="ink" />
          </HStack>
          <Button label={copy.counter.label} variant="outline" onPress={() => n.set(n() + 7)} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <Counter label={copy.counter.label} value={n()} places={3} size="small" />
          <Counter label={copy.counter.label} value={n()} size="large" />
        </HStack>
      </Section>
    </View>
  );
}
