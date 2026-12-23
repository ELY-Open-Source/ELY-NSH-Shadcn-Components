import { View } from "nsh";
import { SpectrumAnalyzer } from "ely/shadcn";
import { copy } from "../copy/signal";
import { Section } from "../section";

const s = copy.spectrum;
const BANDS = s.bands.split(" | ");
const MODES = s.modes.split(" | ");
const LABELS = [s.unit, s.freeze, s.readout];
const LEVELS = Array.from({ length: 32 }, (_, i) => Math.max(0.08, 0.92 - Math.abs(i - 7) * 0.035 - i * 0.012 + 0.08 * Math.sin(i * 1.3)));

/** 0345 SpectrumAnalyzer: the marks of the peaks fall slower than the bars; a tap reads a band. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <SpectrumAnalyzer label={s.label} values={LEVELS} bands={BANDS} modes={MODES} labels={LABELS} />
      </Section>
      <Section title={copy.looks.plain}>
        <SpectrumAnalyzer label={s.label} values={LEVELS} bands={BANDS} modes={MODES} labels={LABELS} variant="plain" />
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <SpectrumAnalyzer label={s.label} values={LEVELS} bands={BANDS} modes={MODES} labels={LABELS} size="small" />
          <SpectrumAnalyzer label={s.label} values={LEVELS} bands={BANDS} modes={MODES} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
