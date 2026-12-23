import { View } from "nsh";
import { MultiSelect, type MultiSelectProps } from "ely/shadcn";
import { copy } from "../copy/selection";
import { Section } from "../section";

const PEOPLE = ["Ada Lovelace", "Alan Turing", "Grace Hopper", "Edsger Dijkstra", "Barbara Liskov", "Donald Knuth", "Margaret Hamilton"].map((title) => ({ value: title, title }));
const CHOSEN = [PEOPLE[0].value, PEOPLE[2].value];
const WORDS = [copy.multi.remove, copy.multi.clear, copy.multi.search, copy.multi.empty];

/** 0030 MultiSelect: rows turn into chips; a chip's button takes one out, the clear button all. */
export function Demo() {
  const reviewers = (props?: Partial<MultiSelectProps>) => <MultiSelect label={copy.multi.label} items={PEOPLE} value={CHOSEN} placeholder={copy.multi.placeholder} words={WORDS} {...props} />;
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap items-start gap-6">
          <View class="w-full max-w-xs">{reviewers({ value: [...CHOSEN, PEOPLE[4].value] })}</View>
          <View class="w-full max-w-xs">{reviewers({ value: [] })}</View>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="w-full max-w-sm gap-6">
          {reviewers({ label: copy.size.small, size: "small" })}
          {reviewers({ label: copy.size.default })}
          {reviewers({ label: copy.size.large, size: "large" })}
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="w-full max-w-sm">{reviewers({ disabled: true })}</View>
      </Section>
    </View>
  );
}
