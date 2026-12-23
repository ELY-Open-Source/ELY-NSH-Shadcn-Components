import { computed, signal, Text, View } from "nsh";
import { Button, Oscilloscope } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy, fill } from "../copy/signal";
import { Section } from "../section";

const POINTS = 96;
const RATE = 0.5;
const WAVES = {
  sine: (t: number) => Math.sin(2 * Math.PI * t),
  square: (t: number) => (t < 0.5 ? 0.8 : -0.8),
  saw: (t: number) => 2 * t - 1,
};
type Wave = keyof typeof WAVES;

/** One period of `wave` as samples from -1 to 1. */
function period(wave: Wave): number[] {
  return Array.from({ length: POINTS }, (_, i) => WAVES[wave](i / POINTS));
}

/** 0344 Oscilloscope: pick a wave, run or hold the trace. */
export function Demo() {
  const wave = signal<Wave>("sine");
  const running = signal(true);
  const samples = computed(() => period(wave()));
  const shown = computed(() => (running() ? RATE : 0));
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <View class="items-start gap-4">
          <Oscilloscope label={copy.scope.label} samples={samples()} rate={shown()} />
          <HStack size="small">
            {(Object.keys(WAVES) as Wave[]).map((w) => (
              <Button label={copy.scope[w]} size="small" variant={wave() === w ? "secondary" : "ghost"} onPress={() => wave.set(w)} />
            ))}
            <Button label={running() ? copy.scope.hold : copy.scope.run} size="small" variant="outline" onPress={() => running.set(!running())} />
          </HStack>
          <Text class="text-sm tabular-nums text-muted-foreground">{fill(copy.scope.rate, { rate: shown().toFixed(2) })}</Text>
        </View>
      </Section>
      <Section title={copy.looks.secondary}>
        <Oscilloscope label={copy.scope.label} samples={period("saw")} rate={RATE} variant="secondary" />
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-start gap-6">
          <Oscilloscope label={copy.scope.label} samples={period("sine")} rate={RATE} size="small" />
          <Oscilloscope label={copy.scope.label} samples={period("square")} rate={RATE} size="large" />
        </View>
      </Section>
    </View>
  );
}
