import { signal, View } from "nsh";
import { Playlist } from "ely/shadcn";
import { copy } from "../copy/playback";
import { Section } from "../section";

const p = copy.playlist;
const TRACKS = p.tracks.split(" | ");
const DURATIONS = p.durations.split(" | ");

/** 0234 Playlist: a press takes the track; the playing row shows moving level bars. */
export function Demo() {
  const at = signal(0);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <Playlist label={p.label} tracks={TRACKS} durations={DURATIONS} value={at()} playing count={p.count} currentLabel={p.playing_a11y} onSelect={({ index }) => at.set(index)} />
          <Playlist label={p.label} tracks={TRACKS} durations={DURATIONS} value={at()} count={p.count} currentLabel={p.playing_a11y} variant="blocks" onSelect={({ index }) => at.set(index)} />
        </View>
      </Section>
    </View>
  );
}
