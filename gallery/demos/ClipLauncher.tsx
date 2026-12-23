import { View } from "nsh";
import { ClipLauncher } from "ely/shadcn";
import { copy } from "../copy/sequencing";
import { Section } from "../section";

const l = copy.cliplauncher;
const TRACKS = l.tracks.split(" | ");
const NAMES = l.clips.split(" | ");
const CLIPS = [NAMES[0], NAMES[1], "", NAMES[2], NAMES[3], "", NAMES[4], "", NAMES[5], NAMES[6], NAMES[7], ""];
const LABELS = [l.scenes, l.empty, l.stop_a11y];

/** 0340 ClipLauncher: a launched clip blinks until the bar line, then plays with a bar sweep; scene and stop keys land on the bar. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <ClipLauncher label={l.label} tracks={TRACKS} clips={CLIPS} labels={LABELS} />
          <ClipLauncher label={l.label} tracks={TRACKS} clips={CLIPS} labels={LABELS} tempo={128} variant="ink" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <ClipLauncher label={l.label} tracks={TRACKS} clips={CLIPS} labels={LABELS} size="small" />
          <ClipLauncher label={l.label} tracks={TRACKS} clips={CLIPS} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
