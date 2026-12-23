import { View } from "nsh";
import { BpmDisplay } from "ely/shadcn";
import { copy } from "../copy/displays";
import { Section } from "../section";

const t = copy.bpm;
const LABELS = [t.tap, t.unit, t.sync];

/** 0326 BpmDisplay: the beat lamp flashes on each beat; taps set the tempo; sync locks it. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <BpmDisplay label={t.label} labels={LABELS} />
          <BpmDisplay label={t.label} value={128} labels={LABELS} variant="lcd" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="gap-4">
          <BpmDisplay label={t.label} value={96} labels={LABELS} connected />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <BpmDisplay label={t.label} value={174} labels={LABELS} size="small" />
          <BpmDisplay label={t.label} value={84} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
