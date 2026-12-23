import { signal, View } from "nsh";
import { Button, ProgressRing } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/feedback";
import { Section } from "../section";

/** 0078 ProgressRing: the arc sweeps to each new value inside its tick ring. */
export function Demo() {
  const value = signal(62);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4 items-start">
          <HStack>
            <ProgressRing label={copy.ring.label} value={value()} format={copy.ring.value} />
            <ProgressRing label={copy.ring.label} value={value()} format={copy.ring.value} variant="segments" />
          </HStack>
          <Button label={copy.ring.label} variant="outline" onPress={() => value.set((value() + 17) % 101)} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <ProgressRing label={copy.ring.label} value={value()} format={copy.ring.value} size="small" />
          <ProgressRing label={copy.ring.label} value={value()} format={copy.ring.value} size="large" />
        </HStack>
      </Section>
    </View>
  );
}
