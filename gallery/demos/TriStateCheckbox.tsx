import { View } from "nsh";
import { TriStateCheckbox } from "ely/shadcn";
import { copy } from "../copy/switches";
import { Section } from "../section";

const ITEMS = copy.tri.items.split(" | ");

/** 0044 TriStateCheckbox: the parent shows a dash while only some of its children are checked. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.states}>
        <View class="flex-row flex-wrap gap-x-12 gap-y-8">
          <TriStateCheckbox label={copy.tri.label} items={ITEMS} value={[ITEMS[1]]} />
          <TriStateCheckbox label={copy.tri.label} items={ITEMS} value={ITEMS} />
          <TriStateCheckbox label={copy.tri.label} items={ITEMS} />
          <TriStateCheckbox label={copy.tri.label} items={ITEMS} value={[ITEMS[1]]} disabled />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap gap-x-12 gap-y-8">
          <TriStateCheckbox label={copy.tri.label} items={ITEMS} value={[ITEMS[0]]} size="small" />
          <TriStateCheckbox label={copy.tri.label} items={ITEMS} value={[ITEMS[0]]} size="large" />
        </View>
      </Section>
    </View>
  );
}
