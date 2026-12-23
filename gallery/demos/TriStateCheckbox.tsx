import { View } from "nsh";
import { TriStateCheckbox } from "ely/shadcn";
import { copy } from "../copy/switches";
import { Section } from "../section";

const ITEMS = copy.tri.items.split(" | ");

/** 0044 TriStateCheckbox: the parent shows a dash while some children are checked. */
export function Demo() {
  return (
    <View class="gap-6 w-80">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <TriStateCheckbox label={copy.tri.label} items={ITEMS} value={[ITEMS[0], ITEMS[2]]} mixed={copy.tri.mixed} />
          <TriStateCheckbox label={copy.tri.label} items={ITEMS} value={ITEMS} mixed={copy.tri.mixed} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <TriStateCheckbox label={copy.tri.label} items={ITEMS} value={[ITEMS[1]]} mixed={copy.tri.mixed} size="small" />
          <TriStateCheckbox label={copy.tri.label} items={ITEMS} value={[ITEMS[1]]} mixed={copy.tri.mixed} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <TriStateCheckbox label={copy.tri.label} items={ITEMS} value={[ITEMS[3]]} mixed={copy.tri.mixed} disabled />
      </Section>
    </View>
  );
}
