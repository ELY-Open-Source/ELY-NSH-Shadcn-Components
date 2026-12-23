import { View } from "nsh";
import { PlaybackSpeed } from "ely/shadcn";
import { copy } from "../copy/playback";
import { Section } from "../section";

/** 0240 PlaybackSpeed: a segment for each rate, the rates along a track, and the other two sizes. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <PlaybackSpeed label={copy.speed.label} normal={copy.speed.normal} />
          <PlaybackSpeed label={copy.speed.label} normal={copy.speed.normal} value={1.5} variant="slider" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <PlaybackSpeed label={copy.speed.label} normal={copy.speed.normal} size="small" />
          <PlaybackSpeed label={copy.speed.label} normal={copy.speed.normal} size="large" />
        </View>
      </Section>
    </View>
  );
}
