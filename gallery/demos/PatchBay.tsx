import { View } from "nsh";
import { PatchBay } from "ely/shadcn";
import { copy } from "../copy/panels";
import { copy as sequencing } from "../copy/sequencing";
import { Section } from "../section";

const s = copy.patchbay;
const { looks } = sequencing;
const OUTPUTS = s.outputs.split(" | ");
const INPUTS = s.inputs.split(" | ");
const LABELS = [s.out_row, s.in_row, s.hint, s.link_a11y, s.clear_a11y];

/** 0356 PatchBay: tap an output, then an input; the cable runs from one to the other. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={looks.default}>
        <PatchBay label={s.label} outputs={OUTPUTS} inputs={INPUTS} values={[0, 0, 2, 1, 3, 3]} labels={LABELS} />
      </Section>
      <Section title={looks.plain}>
        <PatchBay label={s.label} outputs={OUTPUTS} inputs={INPUTS} values={[4, 4, 1, 5]} labels={LABELS} variant="plain" />
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <PatchBay label={s.label} outputs={OUTPUTS} inputs={INPUTS} values={[1, 2]} labels={LABELS} size="small" />
          <PatchBay label={s.label} outputs={OUTPUTS} inputs={INPUTS} values={[0, 1, 5, 4]} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
