import { cleanup, signal, View } from "nsh";
import { LedBar } from "ely/shadcn";
import { copy } from "../copy/displays";
import { Section } from "../section";

const b = copy.ledbar;
const LEVELS = [0.62, 0.48, 0.84, 0.55, 0.96, 0.4];

/** 0322 LedBar: the lights fade on as the level passes them; lines under the row mark where it gets high and too high. */
export function Demo() {
  const beat = signal(0);
  const timer = setInterval(() => beat.set((beat() + 1) % LEVELS.length), 700);
  cleanup(() => clearInterval(timer));
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <LedBar label={b.label} value={LEVELS[beat()]} readout={b.readout} segments={24} />
          <LedBar label={b.label} value={LEVELS[beat()]} readout={b.readout} segments={20} variant="dot" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <LedBar label={b.label} value={0.8} readout={b.readout} size="small" />
          <LedBar label={b.label} value={0.8} readout={b.readout} />
          <LedBar label={b.label} value={0.8} readout={b.readout} size="large" />
        </View>
      </Section>
    </View>
  );
}
