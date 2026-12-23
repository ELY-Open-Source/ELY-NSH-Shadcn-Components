import { signal, View } from "nsh";
import { Scrubber, SubtitleTrack } from "ely/shadcn";
import { copy } from "../copy/playback";
import { Section } from "../section";

const TRACKS = copy.subtitle.tracks.split(" | ");
const CUES = copy.subtitle.cues.split(" | ");
const TIMES = [0, 6, 12, 18];

/** 0241 SubtitleTrack: the caption at a position in a film, and all of them to seek by. */
export function Demo() {
  const at = signal(7);
  const track = signal(1);
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-md gap-4">
          <SubtitleTrack label={copy.subtitle.label} off={copy.subtitle.off} tracks={TRACKS} cues={CUES} times={TIMES} at={at()} value={track()} onSelect={({ index }) => track.set(index)} />
          <Scrubber label={copy.scrubber.seek_a11y} value={at()} duration={24} onSeek={({ value }) => at.set(value)} />
          <SubtitleTrack label={copy.subtitle.transcript} cues={CUES} times={TIMES} at={at()} variant="transcript" onSeek={({ value }) => at.set(value)} />
        </View>
      </Section>
    </View>
  );
}
