import { signal, Text, View } from "nsh";
import { CheckboxGroup } from "ely/shadcn";
import { copy, fill } from "../copy/switches";
import { Section } from "../section";

const ITEMS = copy.checks.items.split(" | ");
const HINTS = copy.checks.hints.split(" | ");
const START = [ITEMS[0], ITEMS[2], ITEMS[4]];
const TITLES = copy.checkcard.titles.split(" | ");
const BODIES = copy.checkcard.bodies.split(" | ");
const META = copy.checkcard.meta.split(" | ");

/** 0042 CheckboxGroup: each check lights a cell in the strip; CheckCard (0045) frames each module as a card. */
export function Demo() {
  const active = signal(START.length);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <View class="gap-2 w-80">
            <CheckboxGroup label={copy.checks.label} items={ITEMS} hints={HINTS} value={START} onChange={({ value }) => active.set(value.length)} />
            <Text class="font-mono text-xs text-foreground">{fill(copy.checks.count, { n: active(), total: ITEMS.length })}</Text>
          </View>
          <CheckboxGroup label={copy.checkcard.label} items={TITLES} hints={BODIES} meta={META} value={[TITLES[0], TITLES[2]]} variant="card" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6 w-80">
          <CheckboxGroup label={copy.checks.label} items={ITEMS} value={START} size="small" />
          <CheckboxGroup label={copy.checks.label} items={ITEMS} value={START} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <CheckboxGroup label={copy.checkcard.label} items={TITLES} hints={BODIES} meta={META} value={[TITLES[1]]} variant="card" disabled />
      </Section>
    </View>
  );
}
