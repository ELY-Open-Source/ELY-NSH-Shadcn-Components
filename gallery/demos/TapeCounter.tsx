import { cleanup, signal, View } from "nsh";
import { TapeCounter } from "ely/shadcn";
import { copy } from "../copy/displays";
import { Section } from "../section";

const c = copy.tapecounter;
const LABELS = [c.reset, c.readout_a11y];

/** 0325 TapeCounter: the wheels roll on with the tape and the short way back to zero. */
export function Demo() {
  const count = signal(1996);
  const timer = setInterval(() => count.set(count() + 1), 900);
  cleanup(() => clearInterval(timer));
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <TapeCounter label={c.label} value={count()} labels={LABELS} onReset={() => count.set(0)} />
          <TapeCounter label={c.label} value={count()} labels={LABELS} variant="filled" onReset={() => count.set(0)} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <TapeCounter label={c.label} value={412} labels={LABELS} size="small" />
          <TapeCounter label={c.label} value={412} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
