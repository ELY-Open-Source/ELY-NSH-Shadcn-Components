import { View } from "nsh";
import { RelativeTime } from "ely/shadcn";
import { copy } from "../copy/typography";
import { Section } from "../section";

const UNITS = copy.time.units.split(" | ");
const NOW = Date.now();
const HOUR_MS = 3_600_000;

/** 0071 RelativeTime: on one line, or under its label in a list of details. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <RelativeTime time={NOW - 42_000} label={copy.time.deployed} units={UNITS} />
          <View class="flex-row flex-wrap gap-10">
            <RelativeTime time={NOW - 3 * HOUR_MS} label={copy.time.deployed} units={UNITS} variant="stamp" />
            <RelativeTime time={NOW - 12 * 24 * HOUR_MS} label={copy.time.created} units={UNITS} variant="stamp" />
          </View>
        </View>
      </Section>
    </View>
  );
}
