import { cleanup, signal, View } from "nsh";
import { TapeCounter } from "ely/shadcn";
import { copy } from "../copy/displays";
import { Section } from "../section";

const c = copy.tapecounter;
const LABELS = [c.reset, c.readout_a11y];

/** 0325 TapeCounter: wheels roll the short way through each carry; reset spins them home. */
export function Demo() {
  const level = signal(1996);
  const timer = setInterval(() => level.set(level() + 1), 400);
  cleanup(() => clearInterval(timer));
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <TapeCounter label={c.label} value={level()} labels={LABELS} />
          <TapeCounter label={c.label} value={level()} labels={LABELS} variant="ink" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <TapeCounter label={c.label} value={level()} labels={LABELS} size="small" />
          <TapeCounter label={c.label} value={level()} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
