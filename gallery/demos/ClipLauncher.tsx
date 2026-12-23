import { View } from "nsh";
import { ClipLauncher } from "ely/shadcn";
import { copy } from "../copy/sequencing";
import { Section } from "../section";

const l = copy.cliplauncher;
const TRACKS = l.tracks.split(" | ");
const NAMES = l.clips.split(" | ");
const CLIPS = [NAMES[0], NAMES[1], "", NAMES[2], NAMES[3], "", NAMES[4], "", NAMES[5], NAMES[6], NAMES[7], ""];
const LABELS = [l.scenes, l.empty, l.stop_a11y];

/** 0340 ClipLauncher: a launched clip waits for the bar, then fills as it plays; a scene launches its whole row. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.outline}>
        <ClipLauncher label={l.label} tracks={TRACKS} clips={CLIPS} labels={LABELS} />
      </Section>
      <Section title={copy.looks.secondary}>
        <ClipLauncher label={l.label} tracks={TRACKS} clips={CLIPS} labels={LABELS} tempo={128} variant="secondary" />
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <ClipLauncher label={l.label} tracks={TRACKS} clips={CLIPS} labels={LABELS} size="small" />
          <ClipLauncher label={l.label} tracks={TRACKS} clips={CLIPS} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
