import { View } from "nsh";
import { LfoShape } from "ely/shadcn";
import { copy } from "../copy/signal";
import { Section } from "../section";

const s = copy.lfo;
const SHAPES = s.shapes.split(" | ");
const LABELS = [s.rate, s.depth, s.sync, s.readout];

/** 0347 LfoShape: a dot rides the wave at the rate; a new shape unfolds from the middle. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <LfoShape label={s.label} shapes={SHAPES} values={[0.8, 0.9]} labels={LABELS} />
      </Section>
      <Section title={copy.looks.plain}>
        <LfoShape label={s.label} shapes={SHAPES} value={4} values={[2, 0.6]} labels={LABELS} variant="plain" />
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <LfoShape label={s.label} shapes={SHAPES} value={1} values={[1.5, 0.7]} labels={LABELS} size="small" />
          <LfoShape label={s.label} shapes={SHAPES} value={2} values={[0.4, 1]} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
