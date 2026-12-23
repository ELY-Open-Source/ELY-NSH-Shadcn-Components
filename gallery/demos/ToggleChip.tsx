import { View } from "nsh";
import { ToggleChip } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/switches";
import { Section } from "../section";

const LEVELS = copy.chip.items.split(" | ");

/** 0046 ToggleChip: filters that turn on and off on their own. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <HStack>
          {LEVELS.map((level, i) => (
            <ToggleChip label={level} pressed={i < 2} />
          ))}
        </HStack>
        <HStack>
          {LEVELS.map((level, i) => (
            <ToggleChip label={level} pressed={i < 2} variant="primary" />
          ))}
        </HStack>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <ToggleChip label={copy.size.small} pressed size="small" />
          <ToggleChip label={copy.size.default} pressed />
          <ToggleChip label={copy.size.large} pressed size="large" />
        </HStack>
      </Section>
      <Section title={copy.sections.states}>
        <HStack>
          <ToggleChip label={LEVELS[0]} pressed disabled />
          <ToggleChip label={LEVELS[1]} disabled />
        </HStack>
      </Section>
    </View>
  );
}
