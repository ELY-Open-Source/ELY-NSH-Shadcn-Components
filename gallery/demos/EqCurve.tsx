import { View } from "nsh";
import { EqCurve } from "ely/shadcn";
import { copy } from "../copy/signal";
import { Section } from "../section";

const s = copy.eq;
const BANDS = s.bands.split(" | ");
const LABELS = [s.readout, s.bypass, s.node_a11y];
const SETTINGS = [0.12, 0.35, 0.38, -0.4, 0.62, 0.25, 0.88, 0.5];

/** 0349 EqCurve: each band's shape rides its node natively; the sum redraws on release, bypass flattens it. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <EqCurve label={s.label} bands={BANDS} values={SETTINGS} labels={LABELS} />
          <EqCurve label={s.label} bands={BANDS} values={SETTINGS} labels={LABELS} variant="outline" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <EqCurve label={s.label} bands={BANDS} values={SETTINGS} labels={LABELS} size="small" />
          <EqCurve label={s.label} bands={BANDS} values={SETTINGS} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
