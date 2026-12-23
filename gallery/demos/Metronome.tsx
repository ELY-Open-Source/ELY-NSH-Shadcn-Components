import { View } from "nsh";
import { Metronome } from "ely/shadcn";
import { copy } from "../copy/sequencing";
import { Section } from "../section";

const m = copy.metronome;
const METERS = m.meters.split(" | ");
const LABELS = [m.start, m.stop, m.readout, m.beat_a11y];

/** 0337 Metronome: the weight stands lower on the rod the faster it swings; the long dot is the first beat. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <Metronome label={m.label} meters={METERS} labels={LABELS} playing />
      </Section>
      <Section title={copy.looks.plain}>
        <Metronome label={m.label} value={72} meter={2} meters={METERS} labels={LABELS} variant="plain" />
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-start gap-6">
          <Metronome label={m.label} value={160} meter={1} meters={METERS} labels={LABELS} size="small" />
          <Metronome label={m.label} meters={METERS} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
