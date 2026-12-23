import { View } from "nsh";
import { Timeline } from "ely/shadcn";
import { copy } from "../copy/data";
import { Section } from "../section";

const EVENTS = copy.timeline.events.split(" | ");
const DETAILS = copy.timeline.details.split(" | ");
const TIMES = ["14:02:05", "14:02:08", "14:02:41", "14:02:50", "14:02:52"];

/** 0151 Timeline: what is done, what goes on and what comes; press an event to open its detail. */
export function Demo() {
  const deployment = { label: copy.timeline.label, events: EVENTS, details: DETAILS, now: copy.timeline.now };
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-10">
          <View class="w-full max-w-lg">
            <Timeline {...deployment} times={TIMES.slice(0, 3)} current={2} />
          </View>
          <View class="w-full max-w-80">
            <Timeline {...deployment} times={TIMES.slice(0, 3)} current={2} variant="stacked" />
          </View>
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="w-full max-w-lg">
          <Timeline {...deployment} times={TIMES} current={EVENTS.length} />
        </View>
      </Section>
    </View>
  );
}
