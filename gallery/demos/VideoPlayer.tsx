import { View } from "nsh";
import { VideoPlayer } from "ely/shadcn";
import film from "../assets/film.mp4";
import poster from "../assets/film.webp?url";
import { copy } from "../copy/playback";
import { Section } from "../section";

const LABELS = [
  copy.videoplayer.play_a11y,
  copy.videoplayer.pause_a11y,
  copy.mediacontrols.back_a11y,
  copy.mediacontrols.forward_a11y,
  "",
  copy.videoplayer.seek_a11y,
  copy.videoplayer.mute_a11y,
  copy.videoplayer.unmute_a11y,
  copy.videoplayer.fullscreen_enter_a11y,
  copy.videoplayer.fullscreen_exit_a11y,
  copy.videoplayer.captions_on_a11y,
  copy.videoplayer.captions_off_a11y,
  copy.videoplayer.buffering,
];
const CUES = copy.subtitle.cues.split(" | ");
const TIMES = [0, 6, 12, 18];

/** 0232 VideoPlayer: a short film with captions, in the page and across it. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-xl">
          <VideoPlayer src={film} poster={poster} title={copy.videoplayer.title} labels={LABELS} cues={CUES} times={TIMES} />
        </View>
      </Section>
      <Section title={copy.videoplayer.theater}>
        <VideoPlayer src={film} poster={poster} title={copy.videoplayer.title} labels={LABELS} cues={CUES} times={TIMES} variant="theater" />
      </Section>
    </View>
  );
}
