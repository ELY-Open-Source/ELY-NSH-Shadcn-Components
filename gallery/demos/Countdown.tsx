import { View } from "nsh";
import { Countdown } from "ely/shadcn";
import { copy } from "../copy/datetime";
import { Section } from "../section";

const UNITS = copy.countdown.units.split(" | ");
const SHORT = copy.countdown.units_short.split(" | ");
const MINUTE = 60_000;
const DAY = 24 * 60 * MINUTE;

/** 0210 Countdown: each digit rolls to the next; at zero the closing words take the numbers' place. */
export function Demo() {
  const start = Date.now();
  const maintenance = start + 2 * DAY + 184 * MINUTE + 30_000;
  const trial = start + 13 * DAY + 95 * MINUTE;
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-8">
          <Countdown label={copy.countdown.label} target={maintenance} units={UNITS} done={copy.countdown.done} />
          <Countdown label={copy.countdown.inline_label} target={trial} units={SHORT} done={copy.countdown.done} variant="inline" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-8">
          <Countdown label={copy.size.small} target={maintenance} units={UNITS} done={copy.countdown.done} size="small" />
          <Countdown label={copy.size.large} target={maintenance} units={UNITS} done={copy.countdown.done} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <Countdown label={copy.countdown.done_label} target={start} units={UNITS} done={copy.countdown.done_words} />
      </Section>
    </View>
  );
}
