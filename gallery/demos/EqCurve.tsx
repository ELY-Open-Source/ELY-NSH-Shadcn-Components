import { View } from "nsh";
import { EqCurve } from "ely/shadcn";
import { copy } from "../copy/signal";
import { Section } from "../section";

const s = copy.eq;
const BANDS = s.bands.split(" | ");
const LABELS = [s.readout, s.bypass, s.node_a11y];
const SETTINGS = [0.12, 0.35, 0.38, -0.4, 0.62, 0.25, 0.88, 0.5];

/** 0349 EqCurve: a band follows its handle; the sum catches up as it is let go. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <EqCurve label={s.label} bands={BANDS} values={SETTINGS} labels={LABELS} />
      </Section>
      <Section title={copy.looks.plain}>
        <EqCurve label={s.label} bands={BANDS} values={SETTINGS} labels={LABELS} variant="plain" />
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <EqCurve label={s.label} bands={BANDS} values={SETTINGS} labels={LABELS} size="small" />
          <EqCurve label={s.label} bands={BANDS} values={SETTINGS} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
