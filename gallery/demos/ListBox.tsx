import { signal, Text, View } from "nsh";
import { ListBox } from "ely/shadcn";
import { copy, fill } from "../copy/selection";
import { Section } from "../section";

const GROUPS = copy.listbox.groups.split(" | ");
const ITEMS = copy.listbox.items.split(" | ").map((title, i) => ({ value: title, title, group: GROUPS[i < 4 ? 0 : 1] }));

/** 0035 ListBox: an open preset list; arrows and typeahead move the choice. */
export function Demo() {
  const loaded = signal(ITEMS[1].value);
  return (
    <View class="gap-6 w-80">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <ListBox label={copy.listbox.label} items={ITEMS} value={loaded()} onChange={({ value }) => loaded.set(value)} />
          <Text class="font-mono text-xs text-foreground">{fill(copy.listbox.value, { value: loaded() })}</Text>
          <ListBox label={copy.listbox.label} items={ITEMS} variant="quiet" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <ListBox label={copy.listbox.label} items={ITEMS} size="small" />
          <ListBox label={copy.listbox.label} items={ITEMS} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <ListBox label={copy.listbox.label} items={ITEMS} value={ITEMS[5].value} disabled />
      </Section>
    </View>
  );
}
