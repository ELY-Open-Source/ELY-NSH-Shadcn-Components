import { signal, View } from "nsh";
import { Tag } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/feedback";
import { Section } from "../section";

const ITEMS = copy.tagchip.items.split(" | ");

/** 0074 Tag: the remove key punches a chip out of the row. */
export function Demo() {
  const items = signal(ITEMS);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <HStack>
          {items().map((item, i) => (
            <Tag label={item} remove={copy.tagchip.remove} variant={(["outline", "primary", "secondary"] as const)[i % 3]} onRemove={() => items.set(items().filter((x) => x !== item))} />
          ))}
        </HStack>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <Tag label={ITEMS[0]} size="small" />
          <Tag label={ITEMS[1]} size="large" variant="primary" />
        </HStack>
      </Section>
      <Section title={copy.sections.states}>
        <Tag label={ITEMS[2]} remove={copy.tagchip.remove} disabled />
      </Section>
    </View>
  );
}
