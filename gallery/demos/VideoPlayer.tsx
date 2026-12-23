import { View } from "nsh";
import { VideoPlayer } from "ely/shadcn";
import scope from "../assets/scope.mp4";
import panel from "../assets/panel.png?url";
import { copy } from "../copy/playback";
import { Section } from "../section";

const v = copy.videoplayer;
const m = copy.mediacontrols;
const LABELS = [v.play_a11y, v.pause_a11y, m.back_a11y, m.forward_a11y, m.settings_a11y, v.seek_a11y, v.mute_a11y, v.unmute_a11y, v.fullscreen_enter_a11y, v.fullscreen_exit_a11y, v.captions_on_a11y, v.captions_off_a11y, v.buffering];
const CUES = copy.subtitle.cues.split(" | ");
const TIMES = [0, 3, 6, 9];

/** 0232 VideoPlayer: the controls hide after a still moment; the full-screen key lifts the picture over the page. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <VideoPlayer src={scope} poster={panel} title={v.title} labels={LABELS} cues={CUES} times={TIMES} />
          <VideoPlayer src={scope} poster={panel} title={v.title} labels={LABELS} cues={CUES} times={TIMES} variant="theater" />
        </View>
      </Section>
    </View>
  );
}
