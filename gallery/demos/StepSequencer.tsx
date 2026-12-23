import { View } from "nsh";
import { StepSequencer } from "ely/shadcn";
import { copy } from "../copy/sequencing";
import { Section } from "../section";

const q = copy.stepseq;
const TRACKS = q.tracks.split(" | ");
const LABELS = [q.step_a11y, q.accent];
const PATTERN = [0b0001000100010001, 0b0001000000010000, 0b1111111111111111 ^ 0b0100010001000100, 0b0010000000100100, 0b1000100010001000];

/** 0331 StepSequencer: the playhead steps through the bar; lit steps flash as it passes; a tap pops a step on or off. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <StepSequencer label={q.label} tracks={TRACKS} values={PATTERN} labels={LABELS} playing />
          <StepSequencer label={q.label} tracks={TRACKS} values={PATTERN} labels={LABELS} tempo={96} playing variant="ink" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <StepSequencer label={q.label} tracks={TRACKS} values={PATTERN} labels={LABELS} size="small" />
          <StepSequencer label={q.label} tracks={TRACKS} values={PATTERN} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
