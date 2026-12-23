import { View } from "nsh";
import { List } from "ely/shadcn";
import { copy, fill } from "../copy/data";
import { Section } from "../section";

const ITEMS = copy.list.items.split(" | ");
const DESCRIPTIONS = copy.list.descriptions.split(" | ");
const COUNT = 100_000;
const PATCHES = Array.from({ length: COUNT }, (_, i) => fill(copy.vlist.item, { n: i + 1 }));

/** 0146 List: a vermilion rail marks the pick; the index look is the 0147 VirtualList over 100,000 rows. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <List label={copy.list.label} items={ITEMS} descriptions={DESCRIPTIONS} empty={copy.list.empty} />
      </Section>
      <Section title={fill(copy.vlist.count, { n: COUNT.toLocaleString("en-US") })}>
        <List label={copy.vlist.label} items={PATCHES} variant="index" size="small" />
      </Section>
      <Section title={copy.sections.states}>
        <List label={copy.list.label} items={[]} empty={copy.list.empty} />
      </Section>
    </View>
  );
}
