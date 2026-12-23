import { cleanup, signal, View } from "nsh";
import { PeakMeter } from "ely/shadcn";
import { copy } from "../copy/displays";
import { Section } from "../section";

const p = copy.peakmeter;
const CHANNELS = copy.vumeter.channels.split(" | ");
const LABELS = [p.hold, p.clip, p.reset_a11y, p.readout];
/** The levels of a song, a pair for each beat. */
const SONG = [[-14, -16], [-9, -12], [-22, -19], [-4.5, -7], [-12, -10], [-26, -24]];

/** 0321 PeakMeter: the columns rise at once and fall slowly; the peak and the clip lamp hold until they are reset. */
export function Demo() {
  const beat = signal(0);
  const timer = setInterval(() => beat.set((beat() + 1) % SONG.length), 400);
  cleanup(() => clearInterval(timer));
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-6">
          <PeakMeter label={p.label} channels={CHANNELS} values={SONG[beat()]} labels={LABELS} />
          <PeakMeter label={p.label} channels={CHANNELS} values={SONG[beat()]} labels={LABELS} variant="mono" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <PeakMeter label={p.label} channels={CHANNELS} values={[-3, 0]} labels={LABELS} size="small" />
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-end gap-6">
          <PeakMeter label={p.label} channels={CHANNELS} values={SONG[beat()]} labels={LABELS} size="small" />
          <PeakMeter label={p.label} channels={CHANNELS} values={SONG[beat()]} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
