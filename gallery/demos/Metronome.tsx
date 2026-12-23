import { View } from "nsh";
import { Metronome } from "ely/shadcn";
import { copy } from "../copy/sequencing";
import { Section } from "../section";

const m = copy.metronome;
const METERS = m.meters.split(" | ");
const LABELS = [m.start, m.stop, m.readout, m.beat_a11y];

/** 0337 Metronome: the pendulum swings in a sine, its weight rides with the tempo, and the lamps flash each beat. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <Metronome label={m.label} meters={METERS} labels={LABELS} playing />
          <Metronome label={m.label} value={72} meters={METERS} meter={2} labels={LABELS} playing variant="ink" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <Metronome label={m.label} value={160} meters={METERS} meter={1} labels={LABELS} size="small" />
          <Metronome label={m.label} meters={METERS} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
