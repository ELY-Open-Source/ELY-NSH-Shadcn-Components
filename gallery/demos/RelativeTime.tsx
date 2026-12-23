import { View } from "nsh";
import { RelativeTime } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/typography";
import { Section } from "../section";

const UNITS = copy.time.units.split(" | ");
const NOW = Date.now();

/** 0071 RelativeTime: the age ticks each second; the LED blinks when the words change. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <HStack>
          <RelativeTime time={NOW - 42_000} label={copy.time.label} units={UNITS} />
          <RelativeTime time={NOW - 3 * 3_600_000} label={copy.time.label} units={UNITS} variant="stamp" />
        </HStack>
      </Section>
    </View>
  );
}
