import { signal, View } from "nsh";
import { Scrubber } from "ely/shadcn";
import { copy } from "../copy/playback";
import { Section } from "../section";

const s = copy.scrubber;
const CHAPTERS = s.chapters.split(" | ");

/** 0242 Scrubber: drag the head, its time tag lifts; chapters cut the rail and name the part under the head. */
export function Demo() {
  const at = signal(64);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <Scrubber label={s.seek_a11y} value={at()} duration={222} buffered={140} bufferLabel={s.buffered_a11y} onSeek={({ value }) => at.set(value)} />
          <Scrubber label={s.seek_a11y} value={at()} duration={222} buffered={140} bufferLabel={s.buffered_a11y} marks={[0, 40, 96, 170]} chapters={CHAPTERS} variant="chapters" onSeek={({ value }) => at.set(value)} />
        </View>
      </Section>
    </View>
  );
}
