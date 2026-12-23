import { cleanup, signal, View } from "nsh";
import { LedRing } from "ely/shadcn";
import { copy } from "../copy/displays";
import { Section } from "../section";

const r = copy.ledring;
const MODES = r.modes.split(" | ");

/** 0323 LedRing: single, fill and spread modes light the ring; a press steps the mode. */
export function Demo() {
  const level = signal(Math.random());
  const timer = setInterval(() => level.set(Math.random()), 1400);
  cleanup(() => clearInterval(timer));
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <View class="flex-row flex-wrap gap-4">
            <LedRing label={r.label} modes={MODES} value={level()} readout={r.readout} />
            <LedRing label={r.label} modes={MODES} value={level()} mode={1} readout={r.readout} variant="ink" />
            <LedRing label={r.label} modes={MODES} value={level()} mode={2} readout={r.readout} />
          </View>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <View class="flex-row flex-wrap gap-4">
            <LedRing label={r.label} modes={MODES} value={level()} mode={1} readout={r.readout} size="small" />
            <LedRing label={r.label} modes={MODES} value={level()} mode={1} readout={r.readout} size="large" />
          </View>
        </View>
      </Section>
    </View>
  );
}
