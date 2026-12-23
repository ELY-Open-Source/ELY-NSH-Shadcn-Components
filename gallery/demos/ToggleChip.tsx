import { View } from "nsh";
import { ToggleChip } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/switches";
import { Section } from "../section";

const CHIPS = copy.toggle_chip.items.split(" | ");

/** 0046 ToggleChip: each chip latches and lights its LED. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <HStack>
            {CHIPS.map((chip, i) => (
              <ToggleChip label={chip} pressed={i === 0} />
            ))}
          </HStack>
          <HStack>
            {CHIPS.map((chip, i) => (
              <ToggleChip label={chip} pressed={i === 1} variant="ink" />
            ))}
          </HStack>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <ToggleChip label={CHIPS[0]} pressed size="small" />
          <ToggleChip label={CHIPS[0]} pressed />
          <ToggleChip label={CHIPS[0]} pressed size="large" />
        </HStack>
      </Section>
      <Section title={copy.sections.states}>
        <HStack>
          <ToggleChip label={CHIPS[3]} disabled />
          <ToggleChip label={CHIPS[4]} pressed disabled />
        </HStack>
      </Section>
    </View>
  );
}
