import { signal, View } from "nsh";
import { Button, Counter } from "ely/shadcn";
import { copy } from "../copy/feedback";
import { Section } from "../section";

/** 0086 Counter: a tally that rolls up with every deployment. */
export function Demo() {
  const today = signal(128);
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="items-start gap-6">
          <View class="flex-row flex-wrap gap-x-10 gap-y-6">
            <Counter label={copy.counter.label} value={today()} />
            <Counter label={copy.counter.builds} value={today() + 17} variant="cells" />
          </View>
          <Button label={copy.counter.add} icon="plus" variant="outline" size="small" onPress={() => today.set(today() + 1)} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-end gap-10">
          <Counter label={copy.counter.label} value={today()} places={3} size="small" />
          <Counter label={copy.counter.label} value={today()} places={3} />
          <Counter label={copy.counter.label} value={today()} places={3} size="large" />
        </View>
      </Section>
    </View>
  );
}
