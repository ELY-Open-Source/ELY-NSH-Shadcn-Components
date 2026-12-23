import { View } from "nsh";
import { PowerToggle } from "ely/shadcn";
import { copy } from "../copy/switches";
import { Section } from "../section";

const WORDS = { label: copy.power.label, on: copy.power.on, off: copy.power.off };

/** 0048 PowerToggle: starts and stops a thing, its state in words beside it. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.states}>
        <View class="flex-row flex-wrap gap-10">
          <PowerToggle {...WORDS} checked />
          <PowerToggle {...WORDS} />
          <PowerToggle {...WORDS} checked disabled />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-center gap-10">
          <PowerToggle {...WORDS} checked size="small" />
          <PowerToggle {...WORDS} checked />
          <PowerToggle {...WORDS} checked size="large" />
        </View>
      </Section>
    </View>
  );
}
