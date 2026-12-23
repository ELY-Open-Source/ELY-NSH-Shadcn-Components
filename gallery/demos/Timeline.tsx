import { View } from "nsh";
import { Timeline } from "ely/shadcn";
import { copy } from "../copy/data";
import { Section } from "../section";

const EVENTS = copy.timeline.events.split(" | ");
const TIMES = copy.timeline.times.split(" | ");
const DETAILS = copy.timeline.details.split(" | ");

/** 0151 Timeline: the current node pulses; a press opens an event's detail. */
export function Demo() {
  const line = (variant?: "ledger") => (
    <Timeline label={copy.timeline.label} events={EVENTS} times={TIMES} details={DETAILS} now={copy.timeline.now} current={3} variant={variant} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {line()}
          {line("ledger")}
        </View>
      </Section>
    </View>
  );
}
