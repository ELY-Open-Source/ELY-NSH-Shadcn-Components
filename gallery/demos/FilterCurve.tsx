import { View } from "nsh";
import { FilterCurve } from "ely/shadcn";
import { copy } from "../copy/signal";
import { Section } from "../section";

const s = copy.filtercurve;
const TYPES = s.types.split(" | ");
const LABELS = [s.cutoff, s.reso, s.readout];

/** 0348 FilterCurve: the cutoff node drags the curve sideways natively; resonance redraws the peak on release. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <FilterCurve label={s.label} types={TYPES} values={[0.55, 0.35]} labels={LABELS} />
          <FilterCurve label={s.label} types={TYPES} value={2} values={[0.4, 0.6]} labels={LABELS} variant="inverse" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <FilterCurve label={s.label} types={TYPES} value={1} values={[0.3, 0.1]} labels={LABELS} size="small" />
          <FilterCurve label={s.label} types={TYPES} value={3} values={[0.6, 0.5]} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
