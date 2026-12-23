import { View } from "nsh";
import { SongArranger } from "ely/shadcn";
import { copy } from "../copy/sequencing";
import { Section } from "../section";

const s = copy.arranger;
const SECTIONS = s.sections.split(" | ");
const TRACKS = s.tracks.split(" | ");
const LABELS = [s.readout, s.block_a11y];
const BLOCKS = [0, 0, 0, 4, 1, 0, 4, 8, 2, 0, 12, 8, 4, 0, 20, 4, 1, 1, 4, 8, 2, 1, 12, 8, 3, 2, 12, 4, 2, 2, 16, 4, 2, 3, 12, 8, 4, 3, 20, 4];

/** 0342 SongArranger: blocks drag along their lanes and snap to the bar; the playhead sweeps the song. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <SongArranger label={s.label} sections={SECTIONS} tracks={TRACKS} values={BLOCKS} labels={LABELS} playing />
          <SongArranger label={s.label} sections={SECTIONS} tracks={TRACKS} values={BLOCKS} labels={LABELS} variant="ink" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <SongArranger label={s.label} sections={SECTIONS} tracks={TRACKS} values={BLOCKS} labels={LABELS} size="small" />
        </View>
      </Section>
    </View>
  );
}
