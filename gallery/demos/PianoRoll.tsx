import { View } from "nsh";
import { PianoRoll } from "ely/shadcn";
import { copy } from "../copy/sequencing";
import { Section } from "../section";

const r = copy.pianoroll;
const LABELS = [r.note_a11y, r.snap, r.empty];
const NOTES = [60, 0, 2, 64, 2, 2, 67, 4, 4, 72, 8, 2, 71, 10, 2, 67, 12, 4];

/** 0332 PianoRoll: a tap draws a note that grows along its length; a drag moves it and it snaps to the grid. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <PianoRoll label={r.label} notes={NOTES} labels={LABELS} />
          <PianoRoll label={r.label} notes={NOTES} value={55} labels={LABELS} variant="ink" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="gap-4">
          <PianoRoll label={r.label} labels={LABELS} size="small" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <PianoRoll label={r.label} notes={NOTES} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
