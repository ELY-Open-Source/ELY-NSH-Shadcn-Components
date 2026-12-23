import { signal, View } from "nsh";
import { MediaControls } from "ely/shadcn";
import { copy } from "../copy/playback";
import { Section } from "../section";

const m = copy.mediacontrols;
const LABELS = [m.play_a11y, m.pause_a11y, m.back_a11y, m.forward_a11y, m.settings_a11y, copy.scrubber.seek_a11y];

/** 0243 MediaControls: the play key pops; the skip keys move ten seconds. */
export function Demo() {
  const playing = signal(false);
  const at = signal(42);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <MediaControls label={m.label} playing={playing()} at={at()} duration={222} buffered={120} labels={LABELS} onPlay={({ playing: p }) => playing.set(p)} onSeek={({ value }) => at.set(value)} />
          <MediaControls label={m.label} playing={playing()} at={at()} duration={222} buffered={120} labels={LABELS} variant="float" onPlay={({ playing: p }) => playing.set(p)} onSeek={({ value }) => at.set(value)} />
        </View>
      </Section>
    </View>
  );
}
