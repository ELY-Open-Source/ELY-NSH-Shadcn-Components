import { View } from "nsh";
import { ChordPad } from "ely/shadcn";
import { copy } from "../copy/sequencing";
import { Section } from "../section";

const c = copy.chordpad;
const CHORDS = c.chords.split(" | ");
const LABELS = [c.key, c.strum];

/** 0339 ChordPad: a struck pad marks its tones on the small keyboard, the root filled in; strum spreads them in time. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.outline}>
        <ChordPad label={c.label} chords={CHORDS} value="C" labels={LABELS} />
      </Section>
      <Section title={copy.looks.secondary}>
        <ChordPad label={c.label} chords={CHORDS} value="C" labels={LABELS} variant="secondary" />
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <ChordPad label={c.label} chords={CHORDS} value="C" labels={LABELS} size="small" />
          <ChordPad label={c.label} chords={CHORDS} value="C" labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
