import { signal, Text, View } from "nsh";
import { ButtonGroup } from "ely/shadcn";
import { copy, fill } from "../copy/buttons";
import { Section } from "../section";

const ITEMS = [copy.group.cut, copy.group.copy, copy.group.paste];

/** 0004 ButtonGroup: one framed row of segments, each its own action. */
export function Demo() {
  const last = signal("-");
  const press = ({ index }: { index: number }) => last.set(ITEMS[index]);
  return (
    <View class="gap-6 items-start">
      <Section title={copy.sections.variants}>
        <View class="gap-2 items-start">
          <ButtonGroup items={ITEMS} label={copy.group.label} onPress={press} />
          <ButtonGroup items={ITEMS} label={copy.group.label} variant="primary" onPress={press} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-2 items-start">
          <ButtonGroup items={ITEMS} label={copy.group.label} size="small" onPress={press} />
          <ButtonGroup items={ITEMS} label={copy.group.label} size="large" onPress={press} />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="gap-2 items-start">
          <ButtonGroup items={ITEMS} label={copy.group.label} disabled />
          <Text class="font-mono text-xs text-foreground">{fill(copy.group.last, { action: last() })}</Text>
        </View>
      </Section>
    </View>
  );
}
