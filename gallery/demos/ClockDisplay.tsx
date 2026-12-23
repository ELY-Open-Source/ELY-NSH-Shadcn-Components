import { View } from "nsh";
import { ClockDisplay } from "ely/shadcn";
import { copy } from "../copy/displays";
import { Section } from "../section";

const k = copy.clockdisplay;
const MODES = k.modes.split(" | ");
const LABELS = [k.am, k.pm, k.sync];

/** The seconds since midnight. */
function seconds() {
  const now = new Date();
  return now.getHours() * 3600 + now.getMinutes() * 60 + now.getSeconds();
}

/** 0329 ClockDisplay: it runs on from the time it is given; press it to switch between 24 and 12 hours. */
export function Demo() {
  const now = seconds();
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <ClockDisplay label={k.label} value={now} modes={MODES} labels={LABELS} connected />
          <ClockDisplay label={k.label} value={now} modes={MODES} mode={1} labels={LABELS} connected variant="filled" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <ClockDisplay label={k.label} value={now} modes={MODES} labels={LABELS} />
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <ClockDisplay label={k.label} value={now} modes={MODES} labels={LABELS} connected size="small" />
          <ClockDisplay label={k.label} value={now} modes={MODES} labels={LABELS} connected size="large" />
        </View>
      </Section>
    </View>
  );
}
