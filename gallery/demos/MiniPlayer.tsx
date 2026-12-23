import { signal, View } from "nsh";
import { MiniPlayer } from "ely/shadcn";
import { copy } from "../copy/playback";
import { Section } from "../section";

const LABELS = [copy.mediacontrols.play_a11y, copy.mediacontrols.pause_a11y, copy.miniplayer.expand_a11y, copy.miniplayer.close_a11y];

/** 0233 MiniPlayer: it rises in; the close key drops it away. */
export function Demo() {
  const playing = signal(false);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4 items-start">
          <MiniPlayer src="asset:/gallery/assets/take1.png" title={copy.miniplayer.title} progress={0.38} playing={playing()} labels={LABELS} onPlay={({ playing: p }) => playing.set(p)} />
          <MiniPlayer src="asset:/gallery/assets/take1.png" title={copy.miniplayer.title} progress={0.72} labels={LABELS} variant="card" />
        </View>
      </Section>
    </View>
  );
}
