import { View } from "nsh";
import { TransferList } from "ely/shadcn";
import { copy } from "../copy/selection";
import { Section } from "../section";

const PEOPLE = ["Ada Lovelace", "Alan Turing", "Grace Hopper", "Edsger Dijkstra", "Barbara Liskov", "Donald Knuth", "Margaret Hamilton"];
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

/** 0038 TransferList: check people on either side, then move them across. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-2xl">
          <TransferList items={PEOPLE} value={[PEOPLE[0], PEOPLE[2]]} words={WORDS} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="w-full max-w-2xl gap-6">
          <TransferList items={PEOPLE} value={[PEOPLE[0]]} words={WORDS} size="small" />
          <TransferList items={PEOPLE} value={[PEOPLE[0]]} words={WORDS} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="w-full max-w-2xl">
          <TransferList items={PEOPLE} value={[PEOPLE[1]]} words={WORDS} disabled />
        </View>
      </Section>
    </View>
  );
}
