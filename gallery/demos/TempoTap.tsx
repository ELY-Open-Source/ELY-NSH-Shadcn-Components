import { View } from "nsh";
import { TempoTap } from "ely/shadcn";
import { copy } from "../copy/sequencing";
import { Section } from "../section";

const t = copy.tempotap;
const LABELS = [t.tap, t.readout, t.hint, t.reset_a11y];

/** 0336 TempoTap: each tap sends a ring out of the pad; once set, the pad edge pulses on the beat. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <View class="flex-row flex-wrap gap-4">
            <TempoTap label={t.label} labels={LABELS} />
            <TempoTap label={t.label} value={124} labels={LABELS} variant="ink" />
          </View>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <View class="flex-row flex-wrap gap-4">
            <TempoTap label={t.label} value={90} labels={LABELS} size="small" />
            <TempoTap label={t.label} labels={LABELS} size="large" />
          </View>
        </View>
      </Section>
    </View>
  );
}
