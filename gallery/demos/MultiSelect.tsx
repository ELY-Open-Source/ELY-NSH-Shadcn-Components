import { signal, Text, View } from "nsh";
import { MultiSelect } from "ely/shadcn";
import { copy, fill } from "../copy/selection";
import { Section } from "../section";

const ITEMS = copy.multi.items.split(" | ").map((title) => ({ value: title, title }));
const START = [ITEMS[0].value, ITEMS[4].value];

/** 0030 MultiSelect: rows toggle into key chips; a chip's × or the clear key takes them out. */
export function Demo() {
  const routed = signal(START.length);
  return (
    <View class="gap-6 w-80">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <MultiSelect
            label={copy.multi.label}
            items={ITEMS}
            value={START}
            placeholder={copy.multi.placeholder}
            remove={copy.multi.remove}
            clear={copy.multi.clear}
            onChange={({ value }) => routed.set(value.length)}
          />
          <Text class="font-mono text-xs text-foreground">{fill(copy.multi.count, { n: routed() })}</Text>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <MultiSelect label={copy.multi.label} items={ITEMS} value={START} remove={copy.multi.remove} clear={copy.multi.clear} size="small" />
          <MultiSelect label={copy.multi.label} items={ITEMS} value={START} remove={copy.multi.remove} clear={copy.multi.clear} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <MultiSelect label={copy.multi.label} items={ITEMS} value={START} remove={copy.multi.remove} clear={copy.multi.clear} disabled />
      </Section>
    </View>
  );
}
