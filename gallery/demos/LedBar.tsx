import { cleanup, signal, View } from "nsh";
import { LedBar } from "ely/shadcn";
import { copy } from "../copy/displays";
import { Section } from "../section";

const b = copy.ledbar;

/** 0322 LedBar: LEDs fade on as the level crosses them, in signal, accent and vermilion zones. */
export function Demo() {
  const level = signal(Math.random());
  const timer = setInterval(() => level.set(Math.random()), 500);
  cleanup(() => clearInterval(timer));
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <LedBar label={b.label} value={level()} readout={b.readout} />
          <LedBar label={b.label} value={level()} readout={b.readout} segments={20} variant="dot" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <LedBar label={b.label} value={level()} readout={b.readout} size="small" />
          <LedBar label={b.label} value={level()} readout={b.readout} size="large" />
        </View>
      </Section>
    </View>
  );
}
