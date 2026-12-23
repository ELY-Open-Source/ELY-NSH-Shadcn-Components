import { View } from "nsh";
import { Waveform } from "ely/shadcn";
import { copy } from "../copy/signal";
import { Section } from "../section";

const s = copy.waveform;
const LABELS = [s.position_a11y, s.region, s.zoom_in_a11y, s.zoom_out_a11y];
const PEAKS = Array.from({ length: 480 }, (_, i) => {
  const beat = (i % 60) / 60;
  return Math.min(1, Math.exp(-beat * 5) * 0.9 + 0.15 * Math.abs(Math.sin(i * 0.37)) + 0.05);
});

/** 0343 Waveform: tap to seek, drag to select, zoom with the keys; the played part fills as the playhead runs. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <Waveform label={s.label} peaks={PEAKS} duration={32} value={4} labels={LABELS} playing />
          <Waveform label={s.label} peaks={PEAKS} duration={32} value={12} labels={LABELS} variant="ink" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <Waveform label={s.label} peaks={PEAKS} duration={32} labels={LABELS} size="small" />
          <Waveform label={s.label} peaks={PEAKS} duration={32} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
