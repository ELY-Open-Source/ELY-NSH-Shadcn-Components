import { cleanup, signal, View } from "nsh";
import { VuMeter } from "ely/shadcn";
import { copy } from "../copy/displays";
import { Section } from "../section";

const v = copy.vumeter;
const CHANNELS = v.channels.split(" | ");
/** The levels of a song, a pair for each beat. */
const SONG = [[-3, -4.5], [-7, -6], [0.8, -1.5], [-5, -3.5], [-1, -2], [-9, -8]];

/** 0320 VuMeter: a needle for each channel; a sign shows in the dial of one that goes over 0 VU. */
export function Demo() {
  const beat = signal(0);
  const timer = setInterval(() => beat.set((beat() + 1) % SONG.length), 600);
  cleanup(() => clearInterval(timer));
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <VuMeter label={v.label} channels={CHANNELS} values={SONG[beat()]} readout={v.readout} />
          <VuMeter label={v.label} channels={CHANNELS} values={SONG[beat()]} readout={v.readout} variant="filled" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <VuMeter label={v.label} channels={CHANNELS} values={SONG[beat()]} readout={v.readout} size="small" />
          <VuMeter label={v.label} channels={CHANNELS} values={SONG[beat()]} readout={v.readout} size="large" />
        </View>
      </Section>
    </View>
  );
}
