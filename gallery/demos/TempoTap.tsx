import { View } from "nsh";
import { TempoTap } from "ely/shadcn";
import { copy } from "../copy/sequencing";
import { Section } from "../section";

const t = copy.tempotap;
const LABELS = [t.tap, t.readout, t.hint, t.reset_a11y];

/** 0336 TempoTap: each tap sends a ring out of the pad; once there is a tempo, its edge pulses on the beat. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.outline}>
        <View class="flex-row flex-wrap items-start gap-6">
          <TempoTap label={t.label} labels={LABELS} />
          <TempoTap label={t.label} value={124} labels={LABELS} />
        </View>
      </Section>
      <Section title={copy.looks.primary}>
        <TempoTap label={t.label} value={96} labels={LABELS} variant="primary" />
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-start gap-6">
          <TempoTap label={t.label} value={90} labels={LABELS} size="small" />
          <TempoTap label={t.label} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
