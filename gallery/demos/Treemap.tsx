import { View } from "nsh";
import { Treemap } from "ely/shadcn";
import { copy } from "../copy/charts";
import { Section } from "../section";

const ITEMS = copy.treemap.items.split(" | ");
const VALUES = [48, 22, 31, 17, 9, 12, 26, 40];

/** 0225 Treemap: tiles open out largest first, each tagged with its name and size; the pointer or a chip reads a tile's share. */
export function Demo() {
  return (
    <View class="gap-6 w-full max-w-96">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <Treemap label={copy.treemap.label} items={ITEMS} values={VALUES} />
          <Treemap label={copy.treemap.label} items={ITEMS} values={VALUES} variant="outline" />
        </View>
      </Section>
    </View>
  );
}
