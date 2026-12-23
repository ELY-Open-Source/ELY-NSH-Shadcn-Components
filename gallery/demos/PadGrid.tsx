import { View } from "nsh";
import { PadGrid } from "ely/shadcn";
import { copy } from "../copy/controls";
import { Section } from "../section";

const g = copy.padgrid;
const LABELS = [g.pad_a11y, copy.drumpad.velocity];

/** 0314 PadGrid: sixteen pads under bank keys; switching bank slides the field in. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <PadGrid label={g.label} pads={g.pads.split(" | ")} banks={g.banks.split(" | ")} labels={LABELS} />
          <PadGrid label={g.label} pads={g.pads.split(" | ")} banks={g.banks.split(" | ")} labels={LABELS} variant="ink" size="small" />
        </View>
      </Section>
    </View>
  );
}
