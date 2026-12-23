import { View } from "nsh";
import { EnvelopeEditor } from "ely/shadcn";
import { copy } from "../copy/signal";
import { Section } from "../section";

const s = copy.envelope;
const LABELS = [...s.stages.split(" | "), s.readout, s.point_a11y];

/** 0346 EnvelopeEditor: drag the handles; a tap between them runs a dot along the line in real time. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <EnvelopeEditor label={s.label} values={[0.08, 0.4, 0.62, 0.9]} labels={LABELS} />
      </Section>
      <Section title={copy.looks.plain}>
        <EnvelopeEditor label={s.label} values={[0.6, 0.2, 0.8, 1.6]} labels={LABELS} variant="plain" />
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <EnvelopeEditor label={s.label} values={[0.02, 0.2, 0.3, 0.4]} labels={LABELS} size="small" />
          <EnvelopeEditor label={s.label} values={[1.2, 0.8, 0.5, 2]} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
