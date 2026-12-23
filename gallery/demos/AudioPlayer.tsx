import { View } from "nsh";
import { AudioPlayer } from "ely/shadcn";
import take from "../assets/take.wav";
import { copy } from "../copy/playback";
import { Section } from "../section";

const c = copy.audioplayer;
const LABELS = [c.play_a11y, c.pause_a11y, c.prev_a11y, c.next_a11y, c.seek_a11y, c.elapsed_a11y, c.remaining_a11y, c.loop_on_a11y, c.loop_off_a11y];
const PEAKS = Array.from({ length: 48 }, (_, i) => 0.25 + 0.75 * Math.abs(Math.sin(i * 0.7) * Math.cos(i * 0.23)));

/** 0231 AudioPlayer: the waveform grows in, played bars light; press the wave to seek; the loop key latches. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <AudioPlayer src={take} title={c.title} source={c.source} peaks={PEAKS} labels={LABELS} />
          <AudioPlayer src={take} title={c.title} source={c.source} peaks={PEAKS} labels={LABELS} variant="strip" />
        </View>
      </Section>
    </View>
  );
}
