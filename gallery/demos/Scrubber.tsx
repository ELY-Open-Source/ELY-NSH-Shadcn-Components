import { signal, View } from "nsh";
import { Scrubber } from "ely/shadcn";
import { copy } from "../copy/playback";
import { Section } from "../section";

const CHAPTERS = copy.scrubber.chapters.split(" | ");

/** 0242 Scrubber: a film with what has loaded, and its chapters. */
export function Demo() {
  const at = signal(64);
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-xl gap-6">
          <Scrubber label={copy.scrubber.seek_a11y} value={at()} duration={222} buffered={140} bufferLabel={copy.scrubber.buffered_a11y} onSeek={({ value }) => at.set(value)} />
          <Scrubber
            label={copy.scrubber.seek_a11y}
            value={at()}
            duration={222}
            buffered={140}
            bufferLabel={copy.scrubber.buffered_a11y}
            marks={[0, 40, 96, 170]}
            chapters={CHAPTERS}
            variant="chapters"
            onSeek={({ value }) => at.set(value)}
          />
        </View>
      </Section>
    </View>
  );
}
