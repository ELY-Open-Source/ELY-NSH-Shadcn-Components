import { View } from "nsh";
import { FaderBank } from "ely/shadcn";
import { copy } from "../copy/controls";
import { Section } from "../section";

const f = copy.faderbank;
const CHANNELS = f.channels.split(" | ");
const LABELS = [f.master, f.readout];
const LEVELS = [-6, -12, -18, -3, -24, -9, 2, -30, -4];

/** 0307 FaderBank: a fader for each channel and one for the mix; a sign shows over each that goes over 0 dB. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <FaderBank label={f.label} channels={CHANNELS} labels={LABELS} values={LEVELS} />
          <FaderBank label={f.label} channels={CHANNELS.slice(0, 4)} labels={LABELS} values={LEVELS} variant="strips" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <FaderBank label={f.label} channels={CHANNELS.slice(0, 4)} labels={LABELS} values={LEVELS} size="small" />
      </Section>
    </View>
  );
}
