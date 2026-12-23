import { signal, Text, View } from "nsh";
import { Select } from "ely/shadcn";
import { copy, fill } from "../copy/selection";
import { Section } from "../section";

const GROUPS = copy.select.groups.split(" | ");
const ITEMS = copy.select.items.split(" | ").map((title, i) => ({ value: title, title, group: GROUPS[i < 3 ? 0 : 1] }));
const RATES = copy.native.items.split(" | ").map((title) => ({ value: title, title }));

/** 0027 Select: drops a grouped list; NativeSelect (0028) opens over the box at the chosen row. */
export function Demo() {
  const output = signal(ITEMS[0].value);
  return (
    <View class="gap-6 w-80">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <Select label={copy.select.label} items={ITEMS} value={output()} placeholder={copy.select.placeholder} clear={copy.select.clear} onChange={({ value }) => output.set(value)} />
          <Text class="font-mono text-xs text-foreground">{fill(copy.select.value, { value: output() })}</Text>
          <Select label={copy.select.label} items={ITEMS} placeholder={copy.select.placeholder} clear={copy.select.clear} variant="quiet" />
          <Select label={copy.native.label} items={RATES} value={RATES[1].value} variant="native" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <Select label={copy.select.label} items={ITEMS} placeholder={copy.select.placeholder} size="small" />
          <Select label={copy.select.label} items={ITEMS} placeholder={copy.select.placeholder} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <Select label={copy.select.label} items={ITEMS} value={ITEMS[3].value} disabled />
      </Section>
    </View>
  );
}
