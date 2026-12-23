import { signal, View } from "nsh";
import { Button, ProgressRing } from "ely/shadcn";
import { copy } from "../copy/feedback";
import { Section } from "../section";

const USAGE = [
  { minutes: 62, bandwidth: 38 },
  { minutes: 71, bandwidth: 54 },
  { minutes: 100, bandwidth: 83 },
];

/** 0078 ProgressRing: how much of a plan is used. */
export function Demo() {
  const at = signal(0);
  const used = () => USAGE[at()];
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="items-start gap-6">
          <View class="flex-row flex-wrap gap-10">
            <ProgressRing label={copy.ring.minutes} value={used().minutes} format={copy.ring.value} />
            <ProgressRing label={copy.ring.bandwidth} value={used().bandwidth} format={copy.ring.value} variant="segments" />
          </View>
          <Button label={copy.ring.refresh} icon="turn" variant="outline" size="small" onPress={() => at.set((at() + 1) % USAGE.length)} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-end gap-10">
          <ProgressRing label={copy.ring.minutes} value={used().minutes} format={copy.ring.value} size="small" />
          <ProgressRing label={copy.ring.minutes} value={used().minutes} format={copy.ring.value} />
          <ProgressRing label={copy.ring.minutes} value={used().minutes} format={copy.ring.value} size="large" />
        </View>
      </Section>
    </View>
  );
}
