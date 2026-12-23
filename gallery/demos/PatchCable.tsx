import { View } from "nsh";
import { PatchCable } from "ely/shadcn";
import { copy } from "../copy/panels";
import { Section } from "../section";

const s = copy.cable;
const JACKS = s.jacks.split(" | ");
const LABELS = [s.plug_a11y];

/** 0355 PatchCable: drag the plug along the row; the cable stretches with it and swings to rest in the jack. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <PatchCable label={s.label} jacks={JACKS} values={[0, 2]} labels={LABELS} />
          <PatchCable label={s.label} jacks={JACKS} values={[1, 3]} labels={LABELS} variant="signal" />
          <PatchCable label={s.label} jacks={JACKS} values={[3, 0]} labels={LABELS} variant="ink" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <PatchCable label={s.label} jacks={JACKS} values={[0, 3]} labels={LABELS} size="small" />
          <PatchCable label={s.label} jacks={JACKS} values={[0, 2]} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
