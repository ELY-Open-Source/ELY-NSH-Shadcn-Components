import { View } from "nsh";
import { KpiStrip } from "ely/shadcn";
import { copy } from "../copy/data";
import { Section } from "../section";

const ITEMS = copy.kpi.items.split(" | ");
const VALUES = copy.kpi.values.split(" | ");

/** 0157 KpiStrip: a changed reading lights its cell vermilion for a moment. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <KpiStrip label={copy.kpi.label} items={ITEMS} values={VALUES} />
          <KpiStrip label={copy.kpi.label} items={ITEMS} values={VALUES} variant="ink" />
        </View>
      </Section>
    </View>
  );
}
