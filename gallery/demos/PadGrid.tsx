import { View } from "nsh";
import { PadGrid } from "ely/shadcn";
import { copy } from "../copy/controls";
import { Section } from "../section";

const g = copy.padgrid;
const PADS = g.pads.split(" | ");
const BANKS = g.banks.split(" | ");
const LABELS = [g.pad_a11y, copy.drumpad.velocity];

/** 0314 PadGrid: sixteen pads a bank; a hit counts on through the banks. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-lg gap-8">
          <PadGrid label={g.label} pads={PADS} banks={BANKS} labels={LABELS} />
          <PadGrid label={g.label} pads={PADS.slice(0, 8)} banks={BANKS} labels={LABELS} variant="filled" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="w-full max-w-lg">
          <PadGrid label={g.label} pads={PADS.slice(0, 8)} banks={BANKS} labels={LABELS} size="small" />
        </View>
      </Section>
    </View>
  );
}
