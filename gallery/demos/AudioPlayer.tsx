import { View } from "nsh";
import { AudioPlayer } from "ely/shadcn";
import peaks from "../assets/episode-peaks.json";
import episode from "../assets/episode.mp3";
import { copy } from "../copy/playback";
import { Section } from "../section";

const LABELS = [
  copy.audioplayer.play_a11y,
  copy.audioplayer.pause_a11y,
  copy.audioplayer.prev_a11y,
  copy.audioplayer.next_a11y,
  copy.audioplayer.seek_a11y,
  copy.audioplayer.elapsed_a11y,
  copy.audioplayer.remaining_a11y,
  copy.audioplayer.loop_on_a11y,
  copy.audioplayer.loop_off_a11y,
];

/** 0231 AudioPlayer: an episode of a podcast as a card, and as one row. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-xl gap-4">
          <AudioPlayer src={episode} title={copy.audioplayer.title} source={copy.audioplayer.source} peaks={peaks} labels={LABELS} />
          <AudioPlayer src={episode} title={copy.audioplayer.title} peaks={peaks} labels={LABELS} variant="strip" />
        </View>
      </Section>
    </View>
  );
}
