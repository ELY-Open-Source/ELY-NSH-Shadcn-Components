import { View } from "nsh";
import { StatCard } from "ely/shadcn";
import { copy } from "../copy/data";
import { Section } from "../section";

const LABELS = copy.stat.labels.split(" | ");
const VALUES = copy.stat.values.split(" | ");
const DELTAS = copy.stat.deltas.split(" | ");
const TREND = (seed: number) => Array.from({ length: 12 }, (_, i) => ((i * 7 + seed * 5) % 11) + i);

/** 0156 StatCard: the change arrow points with its sign; the trace ends on a vermilion dot. */
export function Demo() {
  const card = (i: number, variant?: "ink") => (
    <StatCard label={LABELS[i]} value={VALUES[i]} delta={DELTAS[i]} up={copy.stat.up_a11y} down={copy.stat.down_a11y} period={copy.stat.period} trend={TREND(i)} variant={variant} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          {card(0)}
          {card(1, "ink")}
        </View>
      </Section>
      <Section title={copy.sections.states}>{card(2)}</Section>
    </View>
  );
}
