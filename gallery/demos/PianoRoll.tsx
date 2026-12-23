import { View } from "nsh";
import { PianoRoll } from "ely/shadcn";
import { copy } from "../copy/sequencing";
import { Section } from "../section";

const r = copy.pianoroll;
const LABELS = [r.note_a11y, r.snap, r.empty];
const NOTES = [60, 0, 2, 64, 2, 2, 67, 4, 4, 72, 8, 2, 71, 10, 2, 67, 12, 4];

/** 0332 PianoRoll: a tap draws a note or erases it; a drag moves one and it snaps to the grid. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <PianoRoll label={r.label} notes={NOTES} labels={LABELS} />
      </Section>
      <Section title={copy.looks.plain}>
        <PianoRoll label={r.label} notes={NOTES} value={55} labels={LABELS} variant="plain" />
      </Section>
      <Section title={copy.looks.empty}>
        <PianoRoll label={r.label} labels={LABELS} size="small" />
      </Section>
      <Section title={copy.sections.sizes}>
        <PianoRoll label={r.label} notes={NOTES} labels={LABELS} size="large" />
      </Section>
    </View>
  );
}
