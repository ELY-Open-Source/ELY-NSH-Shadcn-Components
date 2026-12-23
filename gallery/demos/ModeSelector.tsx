import { View } from "nsh";
import { ModeSelector } from "ely/shadcn";
import { copy } from "../copy/panels";
import { copy as sequencing } from "../copy/sequencing";
import { Section } from "../section";

const s = copy.modesel;
const { looks } = sequencing;
const MODES = s.modes.split(" | ");
const LABELS = [s.key, s.mode_a11y];

/** 0360 ModeSelector: the button steps the highlight down the list; a mode pressed takes it at once. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={looks.default}>
        <ModeSelector label={s.label} modes={MODES} labels={LABELS} />
      </Section>
      <Section title={looks.plain}>
        <ModeSelector label={s.label} modes={MODES} value={2} labels={LABELS} variant="plain" />
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-start gap-6">
          <ModeSelector label={s.label} modes={MODES} labels={LABELS} size="small" />
          <ModeSelector label={s.label} modes={MODES} value={4} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
