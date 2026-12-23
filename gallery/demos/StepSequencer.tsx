import { View } from "nsh";
import { StepSequencer } from "ely/shadcn";
import { copy } from "../copy/sequencing";
import { Section } from "../section";

const q = copy.stepseq;
const TRACKS = q.tracks.split(" | ");
const LABELS = [q.step_a11y, q.accent];
const PATTERN = [0b0001000100010001, 0b0001000000010000, 0b1111111111111111 ^ 0b0100010001000100, 0b0010000000100100, 0b1000100010001000];

/** 0331 StepSequencer: a press turns a step on or off; the ones that are on flash as the bar runs through them. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <StepSequencer label={q.label} tracks={TRACKS} values={PATTERN} labels={LABELS} playing />
      </Section>
      <Section title={copy.looks.plain}>
        <StepSequencer label={q.label} tracks={TRACKS} values={PATTERN} labels={LABELS} tempo={96} variant="plain" />
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <StepSequencer label={q.label} tracks={TRACKS} values={PATTERN} labels={LABELS} size="small" />
          <StepSequencer label={q.label} tracks={TRACKS} values={PATTERN} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
