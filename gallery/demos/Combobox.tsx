import { View } from "nsh";
import { Combobox } from "ely/shadcn";
import { copy } from "../copy/selection";
import { Section } from "../section";

const ITEMS = copy.combobox.items.split(" | ").map((title) => ({ value: title, title }));

/** 0029 Combobox: typing narrows the list; a row fills the box. */
export function Demo() {
  return (
    <View class="gap-6 w-80">
      <Section title={copy.sections.variants}>
        <Combobox label={copy.combobox.label} items={ITEMS} placeholder={copy.combobox.placeholder} empty={copy.combobox.empty} />
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <Combobox label={copy.combobox.label} items={ITEMS} placeholder={copy.combobox.placeholder} empty={copy.combobox.empty} size="small" />
          <Combobox label={copy.combobox.label} items={ITEMS} placeholder={copy.combobox.placeholder} empty={copy.combobox.empty} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <Combobox label={copy.combobox.label} items={ITEMS} value={ITEMS[2].value} disabled />
      </Section>
    </View>
  );
}
