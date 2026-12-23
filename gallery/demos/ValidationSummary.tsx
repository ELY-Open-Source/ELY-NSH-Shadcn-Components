import { signal, Text, View } from "nsh";
import { ValidationSummary } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

const ITEMS = copy.summary.items.split(" | ");
const FIELDS = ITEMS.map((item) => item.match(/^[A-Z][A-Z ]*[A-Z](?= [a-z])/)?.[0] ?? item);

/** 0126 ValidationSummary: errors count in one after another and the box shakes as they arrive. */
export function Demo() {
  const went = signal(-1);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <ValidationSummary heading={copy.summary.heading} items={ITEMS} fields={FIELDS} label={copy.summary.label} jump={copy.summary.jump_a11y} onJump={({ index }) => went.set(index)} />
          <ValidationSummary heading={copy.summary.heading} items={ITEMS.slice(0, 2)} fields={FIELDS} label={copy.summary.label} jump={copy.summary.jump_a11y} variant="banner" />
        </View>
      </Section>
      {went() >= 0 ? <Text class="font-mono text-xs text-foreground">{FIELDS[went()]}</Text> : null}
    </View>
  );
}
