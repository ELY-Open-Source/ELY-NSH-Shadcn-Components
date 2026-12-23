import { View } from "nsh";
import { PatternGrid } from "ely/shadcn";
import { copy } from "../copy/sequencing";
import { Section } from "../section";

const g = copy.patterngrid;
const PATTERNS = g.patterns.split(" | ");
const LABELS = [g.queued, g.playing];

/** 0334 PatternGrid: the playing slot sweeps its bar; a queued slot blinks on the beat and takes over at the bar line. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <PatternGrid label={g.label} patterns={PATTERNS} labels={LABELS} />
          <PatternGrid label={g.label} patterns={PATTERNS} value={5} labels={LABELS} tempo={140} variant="ink" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <PatternGrid label={g.label} patterns={PATTERNS} labels={LABELS} size="small" />
          <PatternGrid label={g.label} patterns={PATTERNS} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
