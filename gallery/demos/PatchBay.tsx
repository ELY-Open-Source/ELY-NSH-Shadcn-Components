import { View } from "nsh";
import { PatchBay } from "ely/shadcn";
import { copy } from "../copy/panels";
import { Section } from "../section";

const s = copy.patchbay;
const OUTPUTS = s.outputs.split(" | ");
const INPUTS = s.inputs.split(" | ");
const LABELS = [s.out_row, s.in_row, s.hint, s.link_a11y, s.clear_a11y];

/** 0356 PatchBay: tap an output, then an input; the cable drops and bounces into place. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-4">
          <PatchBay label={s.label} outputs={OUTPUTS} inputs={INPUTS} values={[0, 0, 2, 1, 3, 3]} labels={LABELS} />
          <PatchBay label={s.label} outputs={OUTPUTS} inputs={INPUTS} values={[4, 4, 1, 5]} labels={LABELS} variant="ink" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap gap-4">
          <PatchBay label={s.label} outputs={OUTPUTS} inputs={INPUTS} labels={LABELS} size="small" />
          <PatchBay label={s.label} outputs={OUTPUTS} inputs={INPUTS} values={[0, 1]} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
