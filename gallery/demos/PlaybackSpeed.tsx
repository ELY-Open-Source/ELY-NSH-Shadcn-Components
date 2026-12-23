import { View } from "nsh";
import { PlaybackSpeed } from "ely/shadcn";
import { copy } from "../copy/playback";
import { Section } from "../section";

const s = copy.speed;

/** 0240 PlaybackSpeed: pick a rate on the keys or the ruler; the normal tag shows at 1×. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <PlaybackSpeed label={s.label} normal={s.normal} />
          <PlaybackSpeed label={s.label} normal={s.normal} value={1.5} variant="ruler" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <PlaybackSpeed label={s.label} normal={s.normal} size="small" />
          <PlaybackSpeed label={s.label} normal={s.normal} size="large" />
        </View>
      </Section>
    </View>
  );
}
