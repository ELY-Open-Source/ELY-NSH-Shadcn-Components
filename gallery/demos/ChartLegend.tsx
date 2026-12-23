import { signal, Text, View } from "nsh";
import { ChartLegend, LineChart } from "ely/shadcn";
import { copy } from "../copy/charts";
import { Section } from "../section";

const ITEMS = copy.legend.items.split(" | ");
const VALUES = ITEMS.map((_, s) => Array.from({ length: 10 }, (_, i) => Math.round((Math.sin(i / 2 + s) * 6 - 12 - s * 3) * 10) / 10));

/** 0229 ChartLegend: a key switches its series off and on; the swatch empties and a rule strikes the name. */
export function Demo() {
  const hidden = signal<number[]>([]);
  const shown = () => ITEMS.map((_, i) => i).filter((i) => !hidden().includes(i));
  return (
    <View class="gap-6 w-full max-w-96">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <ChartLegend label={copy.legend.label} items={ITEMS} hidden={copy.legend.hidden_a11y} onToggle={({ index, shown: on }) => hidden.set(on ? hidden().filter((i) => i !== index) : [...hidden(), index])} />
          <LineChart label={copy.linechart.label} series={shown().map((i) => ITEMS[i])} values={shown().map((i) => VALUES[i])} unit={copy.linechart.unit} />
          <ChartLegend label={copy.legend.label} items={ITEMS} hidden={copy.legend.hidden_a11y} variant="column" />
          <Text class="font-mono text-xs text-foreground">{hidden().map((i) => ITEMS[i]).join(" ")}</Text>
        </View>
      </Section>
    </View>
  );
}
