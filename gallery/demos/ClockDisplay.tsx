import { View } from "nsh";
import { ClockDisplay } from "ely/shadcn";
import { copy } from "../copy/displays";
import { Section } from "../section";

const k = copy.clockdisplay;
const MODES = k.modes.split(" | ");
const LABELS = [k.am, k.pm, k.sync];
const now = () => { const d = new Date(); return d.getHours() * 3600 + d.getMinutes() * 60 + d.getSeconds(); };

/** 0329 ClockDisplay: the clock runs each second with blinking colons; a press switches 24 and 12 hour. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <ClockDisplay label={k.label} value={now()} modes={MODES} labels={LABELS} connected />
          <ClockDisplay label={k.label} value={now()} modes={MODES} mode={1} labels={LABELS} variant="lcd" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <ClockDisplay label={k.label} value={now()} modes={MODES} labels={LABELS} size="small" />
          <ClockDisplay label={k.label} value={now()} modes={MODES} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
