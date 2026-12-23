import { View } from "nsh";
import { CheckboxGroup } from "ely/shadcn";
import { copy } from "../copy/switches";
import { Section } from "../section";

const EVENTS = copy.checks.items.split(" | ");
const HINTS = copy.checks.hints.split(" | ");
const EXTRAS = copy.checkcard.titles.split(" | ");
const BODIES = copy.checkcard.bodies.split(" | ");
const PRICES = copy.checkcard.meta.split(" | ");

/** 0042 CheckboxGroup, with 0045 CheckCard as its card variant. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-8">
          <CheckboxGroup label={copy.checks.label} items={EVENTS} hints={HINTS} value={[EVENTS[0], EVENTS[2]]} />
          <CheckboxGroup label={copy.checkcard.label} items={EXTRAS} hints={BODIES} meta={PRICES} value={[EXTRAS[0]]} variant="card" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap gap-x-16 gap-y-8">
          <View class="w-48">
            <CheckboxGroup label={copy.size.small} items={EVENTS} value={[EVENTS[0]]} size="small" />
          </View>
          <View class="w-48">
            <CheckboxGroup label={copy.size.large} items={EVENTS} value={[EVENTS[0]]} size="large" />
          </View>
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <CheckboxGroup label={copy.checks.label} items={EVENTS} value={[EVENTS[1]]} disabled />
      </Section>
    </View>
  );
}
