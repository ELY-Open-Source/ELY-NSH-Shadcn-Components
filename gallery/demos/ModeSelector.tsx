import { View } from "nsh";
import { ModeSelector } from "ely/shadcn";
import { copy } from "../copy/panels";
import { Section } from "../section";

const s = copy.modesel;
const MODES = s.modes.split(" | ");
const LABELS = [s.key, s.mode_a11y];

/** 0360 ModeSelector: MODE steps the lamp down the column; the old lamp decays as the new one snaps on. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-4">
          <ModeSelector label={s.label} modes={MODES} labels={LABELS} />
          <ModeSelector label={s.label} modes={MODES} value={2} labels={LABELS} variant="ink" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap gap-4">
          <ModeSelector label={s.label} modes={MODES} labels={LABELS} size="small" />
          <ModeSelector label={s.label} modes={MODES} value={4} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
