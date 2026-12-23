import { cleanup, signal, View } from "nsh";
import { PeakMeter } from "ely/shadcn";
import { copy } from "../copy/displays";
import { Section } from "../section";

const p = copy.peakmeter;
const CHANNELS = copy.vumeter.channels.split(" | ");
const LABELS = [p.hold, p.clip, p.reset_a11y, p.readout];
const draw = () => CHANNELS.map(() => -40 + Math.random() * 40.5);

/** 0321 PeakMeter: columns rise fast and fall slow; the peak tick holds, and clip latches until reset. */
export function Demo() {
  const level = signal(draw());
  const timer = setInterval(() => level.set(draw()), 300);
  cleanup(() => clearInterval(timer));
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <View class="flex-row flex-wrap gap-6">
            <PeakMeter label={p.label} channels={CHANNELS} values={level()} labels={LABELS} />
            <PeakMeter label={p.label} channels={CHANNELS} values={level()} labels={LABELS} variant="mono" />
          </View>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <View class="flex-row flex-wrap gap-6">
            <PeakMeter label={p.label} channels={CHANNELS} values={level()} labels={LABELS} size="small" />
            <PeakMeter label={p.label} channels={CHANNELS} values={level()} labels={LABELS} size="large" />
          </View>
        </View>
      </Section>
    </View>
  );
}
