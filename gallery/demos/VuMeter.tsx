import { cleanup, signal, View } from "nsh";
import { VuMeter } from "ely/shadcn";
import { copy } from "../copy/displays";
import { Section } from "../section";

const v = copy.vumeter;
const CHANNELS = v.channels.split(" | ");
const draw = () => CHANNELS.map(() => -14 + Math.random() * 16);

/** 0320 VuMeter: needles swing with VU ballistics; the lamp lights in the red zone. */
export function Demo() {
  const level = signal(draw());
  const timer = setInterval(() => level.set(draw()), 600);
  cleanup(() => clearInterval(timer));
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <VuMeter label={v.label} channels={CHANNELS} values={level()} readout={v.readout} />
          <VuMeter label={v.label} channels={CHANNELS} values={level()} readout={v.readout} variant="ink" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <VuMeter label={v.label} channels={CHANNELS} values={level()} readout={v.readout} size="small" />
          <VuMeter label={v.label} channels={CHANNELS} values={level()} readout={v.readout} size="large" />
        </View>
      </Section>
    </View>
  );
}
