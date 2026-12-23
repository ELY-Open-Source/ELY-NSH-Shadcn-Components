import { View } from "nsh";
import { PatchCable } from "ely/shadcn";
import { copy } from "../copy/panels";
import { Section } from "../section";

const s = copy.cable;
const JACKS = s.jacks.split(" | ");
const LABELS = [s.plug_a11y];

/** 0355 PatchCable: drag the plug along the row; the cable follows and swings to rest. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-8">
          <PatchCable label={s.label} jacks={JACKS} values={[0, 2]} labels={LABELS} />
          <PatchCable label={s.label} jacks={JACKS} values={[1, 3]} labels={LABELS} variant="chart" />
          <PatchCable label={s.label} jacks={JACKS} values={[3, 0]} labels={LABELS} variant="muted" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-start gap-8">
          <PatchCable label={s.label} jacks={JACKS} values={[0, 3]} labels={LABELS} size="small" />
          <PatchCable label={s.label} jacks={JACKS} values={[0, 2]} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
