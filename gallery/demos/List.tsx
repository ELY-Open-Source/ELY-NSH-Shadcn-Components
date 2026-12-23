import { View } from "nsh";
import { List } from "ely/shadcn";
import { copy, fill } from "../copy/data";
import { Section } from "../section";

const PROJECTS = ["acme-web", "acme-api", "acme-docs", "acme-status", "acme-cli"];
const DESCRIPTIONS = copy.list.descriptions.split(" | ");
const COUNT = 100_000;
const IDS = Array.from({ length: COUNT }, (_, i) => `dpl_${((i + 1) * 2654435761).toString(36).slice(-8)}`);

/** 0146 List, with 0147 VirtualList as its index variant: press a row to choose it. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-lg">
          <List label={copy.list.label} items={PROJECTS} descriptions={DESCRIPTIONS} />
        </View>
      </Section>
      <Section title={fill(copy.vtable.count, { n: COUNT.toLocaleString("en-US") })}>
        <View class="w-full max-w-lg">
          <List label={copy.vlist.label} items={IDS} variant="index" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="w-full max-w-lg gap-6">
          <List label={copy.list.label} items={PROJECTS.slice(0, 2)} descriptions={DESCRIPTIONS} size="small" />
          <List label={copy.list.label} items={PROJECTS.slice(0, 2)} descriptions={DESCRIPTIONS} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="w-full max-w-lg">
          <List label={copy.list.label} items={[]} empty={copy.list.empty} />
        </View>
      </Section>
    </View>
  );
}
