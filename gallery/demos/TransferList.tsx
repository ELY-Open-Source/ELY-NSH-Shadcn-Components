import { View } from "nsh";
import { TransferList } from "ely/shadcn";
import { copy } from "../copy/selection";
import { Section } from "../section";

const ITEMS = copy.transfer.items.split(" | ");
const WORDS = {
  source: copy.transfer.source,
  target: copy.transfer.target,
  add: copy.transfer.add,
  remove: copy.transfer.remove,
  addAll: copy.transfer.add_all,
  removeAll: copy.transfer.remove_all,
  search: copy.transfer.search,
  count: copy.transfer.count,
  empty: copy.transfer.empty,
};

/** 0038 TransferList: check inputs on either side, then move them across. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <TransferList items={ITEMS} value={[ITEMS[0], ITEMS[2]]} words={WORDS} />
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <TransferList items={ITEMS} words={WORDS} size="small" />
          <TransferList items={ITEMS} words={WORDS} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <TransferList items={ITEMS} value={[ITEMS[1]]} words={WORDS} disabled />
      </Section>
    </View>
  );
}
