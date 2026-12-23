import { signal, View } from "nsh";
import { SubtitleTrack } from "ely/shadcn";
import { copy } from "../copy/playback";
import { Section } from "../section";

const s = copy.subtitle;
const TRACKS = s.tracks.split(" | ");
const CUES = s.cues.split(" | ");
const TIMES = [0, 6, 12, 18];

/** 0241 SubtitleTrack: the cue under the playhead rises in; a transcript line seeks to its start. */
export function Demo() {
  const at = signal(7);
  const track = signal(1);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <SubtitleTrack label={s.label} off={s.off} tracks={TRACKS} cues={CUES} times={TIMES} at={at()} value={track()} onSelect={({ index }) => track.set(index)} />
          <SubtitleTrack label={s.label} off={s.off} tracks={TRACKS} cues={CUES} times={TIMES} at={at()} variant="transcript" onSeek={({ value }) => at.set(value)} />
        </View>
      </Section>
    </View>
  );
}
