import { View } from "nsh";
import { PatternGrid } from "ely/shadcn";
import { copy } from "../copy/sequencing";
import { Section } from "../section";

const g = copy.patterngrid;
const PATTERNS = g.patterns.split(" | ");
const LABELS = [g.queued, g.playing];

/** 0334 PatternGrid: a line runs along the pattern that plays; the one chosen next waits for the end of the bar. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.outline}>
        <PatternGrid label={g.label} patterns={PATTERNS} labels={LABELS} />
      </Section>
      <Section title={copy.looks.secondary}>
        <PatternGrid label={g.label} patterns={PATTERNS} labels={LABELS} value={5} tempo={140} variant="secondary" />
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <PatternGrid label={g.label} patterns={PATTERNS} labels={LABELS} size="small" />
          <PatternGrid label={g.label} patterns={PATTERNS} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
