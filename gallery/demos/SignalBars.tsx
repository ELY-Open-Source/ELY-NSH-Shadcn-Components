import { cleanup, signal, View } from "nsh";
import { SignalBars } from "ely/shadcn";
import { copy } from "../copy/displays";
import { Section } from "../section";

const s = copy.signalbars;
const LABELS = [s.none, s.readout_a11y];
const STRENGTHS = [4, 5, 3, 4, 2, 3];

/** 0328 SignalBars: the bars grow in as the link gets stronger; words stand beside them while there is none. */
export function Demo() {
  const beat = signal(0);
  const timer = setInterval(() => beat.set((beat() + 1) % STRENGTHS.length), 1500);
  cleanup(() => clearInterval(timer));
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap items-center gap-10">
          <SignalBars label={s.label} value={STRENGTHS[beat()]} labels={LABELS} size="large" />
          <SignalBars label={s.label} value={5} labels={LABELS} variant="status" size="large" />
          <SignalBars label={s.label} value={2} labels={LABELS} variant="status" size="large" />
          <SignalBars label={s.label} value={1} labels={LABELS} variant="status" size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <SignalBars label={s.label} value={0} labels={LABELS} />
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-end gap-10">
          <SignalBars label={s.label} value={3} labels={LABELS} size="small" />
          <SignalBars label={s.label} value={3} labels={LABELS} />
          <SignalBars label={s.label} value={6} total={8} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
