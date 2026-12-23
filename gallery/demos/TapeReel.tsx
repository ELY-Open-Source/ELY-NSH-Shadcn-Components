import { View } from "nsh";
import { TapeReel } from "ely/shadcn";
import { copy } from "../copy/signal";
import { Section } from "../section";

const s = copy.reel;
const SPEEDS = s.speed.split(" | ");
const LABELS = [s.play_a11y, s.stop_a11y, s.rewind_a11y, s.forward_a11y, s.readout];

/** 0352 TapeReel: play moves tape from reel to reel while each spins at its pack's speed; stop coasts them to rest. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-4">
          <TapeReel label={s.label} value={420} speeds={SPEEDS} labels={LABELS} />
          <TapeReel label={s.label} value={1200} speeds={SPEEDS} labels={LABELS} variant="ink" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap gap-4">
          <TapeReel label={s.label} speeds={SPEEDS} labels={LABELS} size="small" />
          <TapeReel label={s.label} value={900} speeds={SPEEDS} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
