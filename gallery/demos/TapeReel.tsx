import { View } from "nsh";
import { TapeReel } from "ely/shadcn";
import { copy } from "../copy/signal";
import { Section } from "../section";

const s = copy.reel;
const SPEEDS = s.speed.split(" | ");
const LABELS = [s.play_a11y, s.stop_a11y, s.rewind_a11y, s.forward_a11y, s.readout];

/** 0352 TapeReel: the reel with less tape turns faster; both coast as the tape stops. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <TapeReel label={s.label} value={420} speeds={SPEEDS} labels={LABELS} />
      </Section>
      <Section title={copy.looks.plain}>
        <TapeReel label={s.label} value={1200} speeds={SPEEDS} labels={LABELS} variant="plain" />
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-start gap-6">
          <TapeReel label={s.label} speeds={SPEEDS} labels={LABELS} size="small" />
          <TapeReel label={s.label} value={900} speeds={SPEEDS} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
