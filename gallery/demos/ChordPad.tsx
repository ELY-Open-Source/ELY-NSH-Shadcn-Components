import { View } from "nsh";
import { ChordPad } from "ely/shadcn";
import { copy } from "../copy/sequencing";
import { Section } from "../section";

const c = copy.chordpad;
const CHORDS = c.chords.split(" | ");
const LABELS = [c.key, c.strum];

/** 0339 ChordPad: a struck pad lights its chord tones on the strip; strum spreads them in time. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <ChordPad label={c.label} chords={CHORDS} value="C" labels={LABELS} />
          <ChordPad label={c.label} chords={CHORDS} value="C" labels={LABELS} variant="ink" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <ChordPad label={c.label} chords={CHORDS} value="C" labels={LABELS} size="small" />
          <ChordPad label={c.label} chords={CHORDS} value="C" labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
