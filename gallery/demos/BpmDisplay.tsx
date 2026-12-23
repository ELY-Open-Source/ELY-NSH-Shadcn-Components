import { View } from "nsh";
import { BpmDisplay } from "ely/shadcn";
import { copy } from "../copy/displays";
import { Section } from "../section";

const t = copy.bpm;
const LABELS = [t.tap, t.unit, t.sync];

/** 0326 BpmDisplay: a dot beats the tempo; tap the button in time to set another. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <BpmDisplay label={t.label} labels={LABELS} value={120} />
          <BpmDisplay label={t.label} labels={LABELS} value={128} variant="filled" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <BpmDisplay label={t.label} labels={LABELS} value={96} connected />
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <BpmDisplay label={t.label} labels={LABELS} value={174} size="small" />
          <BpmDisplay label={t.label} labels={LABELS} value={84.5} size="large" />
        </View>
      </Section>
    </View>
  );
}
