import { cleanup, signal, View } from "nsh";
import { SignalBars } from "ely/shadcn";
import { copy } from "../copy/displays";
import { Section } from "../section";

const s = copy.signalbars;
const LABELS = [s.none, s.readout_a11y];

/** 0328 SignalBars: gained bars rise one after another; zero bars blinks no lock. */
export function Demo() {
  const level = signal(Math.round(Math.random() * 5));
  const timer = setInterval(() => level.set(Math.round(Math.random() * 5)), 1500);
  cleanup(() => clearInterval(timer));
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <SignalBars label={s.label} value={level()} labels={LABELS} />
          <SignalBars label={s.label} value={level()} total={8} labels={LABELS} variant="ink" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="gap-4">
          <SignalBars label={s.label} value={0} labels={LABELS} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <SignalBars label={s.label} value={3} labels={LABELS} size="small" />
          <SignalBars label={s.label} value={3} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
