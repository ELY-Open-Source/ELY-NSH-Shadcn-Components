import { View } from "nsh";
import { DynamicFieldList } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

const ITEMS = copy.fieldlist.items.split(" | ");
const ACTIONS = [copy.fieldlist.remove_a11y, copy.fieldlist.up_a11y, copy.fieldlist.down_a11y];
const MAX = 6;

/** 0137 DynamicFieldList: a moved slot flashes its plate; the list stops at its limit and says so. */
export function Demo() {
  const list = (items: string[], variant?: "rows") => (
    <DynamicFieldList title={copy.fieldlist.title} itemLabel={copy.fieldlist.item_label} items={items} max={MAX} add={copy.fieldlist.add} limit={copy.fieldlist.limit} actions={ACTIONS} variant={variant} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {list(ITEMS)}
          {list(ITEMS, "rows")}
        </View>
      </Section>
      <Section title={copy.sections.states}>{list([...ITEMS, ...ITEMS])}</Section>
    </View>
  );
}
