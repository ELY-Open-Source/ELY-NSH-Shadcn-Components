import { View } from "nsh";
import { SampleSlicer } from "ely/shadcn";
import { copy } from "../copy/signal";
import { Section } from "../section";

const s = copy.slicer;
const MODES = s.modes.split(" | ");
const LABELS = [s.slice_a11y, s.marker_a11y, s.count];
const PEAKS = Array.from({ length: 256 }, (_, i) => {
  const hit = i % 32 === 0 || i % 32 === 20 ? 1 : 0;
  return Math.min(1, hit + Math.exp(-((i % 32) - (i % 32 >= 20 ? 20 : 0)) / 5) * 0.8 + 0.06);
});

/** 0351 SampleSlicer: tap a slice to hear it sweep; drag markers to the grid or the nearest transient. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <SampleSlicer label={s.label} peaks={PEAKS} values={[0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875]} modes={MODES} labels={LABELS} />
          <SampleSlicer label={s.label} peaks={PEAKS} values={[0.25, 0.5, 0.75]} duration={4} modes={MODES} labels={LABELS} variant="ink" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <SampleSlicer label={s.label} peaks={PEAKS} values={[0.5]} modes={MODES} labels={LABELS} size="small" />
          <SampleSlicer label={s.label} peaks={PEAKS} values={[0.25, 0.5, 0.75]} modes={MODES} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
