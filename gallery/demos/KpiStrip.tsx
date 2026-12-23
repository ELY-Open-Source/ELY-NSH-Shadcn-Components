import { View } from "nsh";
import { KpiStrip } from "ely/shadcn";
import { copy } from "../copy/data";
import { Section } from "../section";

const ITEMS = copy.kpi.items.split(" | ");
const VALUES = ["1.28M", "96.4 GB", "0.42%", "184 ms", "312"];

/** 0157 KpiStrip: one row where the figures fit, more where they do not; a figure that changes lights up for a moment. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <KpiStrip label={copy.kpi.label} items={ITEMS} values={VALUES} />
          <KpiStrip label={copy.kpi.label} items={ITEMS.slice(0, 3)} values={VALUES} variant="muted" />
        </View>
      </Section>
    </View>
  );
}
