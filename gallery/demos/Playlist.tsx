import { signal, View } from "nsh";
import { Playlist } from "ely/shadcn";
import { copy } from "../copy/playback";
import { Section } from "../section";

const TRACKS = copy.playlist.tracks.split(" | ");
const DURATIONS = ["24:18", "31:02", "18:45", "27:30", "42:11", "22:09"];

/** 0234 Playlist: the episodes of a podcast, the current one playing. */
export function Demo() {
  const at = signal(1);
  const playlist = (variant?: "card") => (
    <Playlist
      label={copy.playlist.label}
      tracks={TRACKS}
      durations={DURATIONS}
      value={at()}
      playing
      count={copy.playlist.count}
      currentLabel={copy.playlist.playing_a11y}
      variant={variant}
      onSelect={({ index }) => at.set(index)}
    />
  );
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-md">{playlist()}</View>
      </Section>
      <Section title={copy.playlist.cards}>
        <View class="w-full max-w-md">{playlist("card")}</View>
      </Section>
    </View>
  );
}
