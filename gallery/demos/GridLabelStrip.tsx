import { View } from "nsh";
import { GridLabelStrip } from "ely/shadcn";
import { copy } from "../copy/panels";
import { Section } from "../section";

const s = copy.gridlabel;
const NAMES = s.names.split(" | ");
const BANKS = [...NAMES, ...NAMES.slice().reverse()];
const LABELS = [s.bank, s.prev_a11y, s.next_a11y];

/** 0357 GridLabelStrip: tap a cell to choose it; a bank change flips the names in a cascade. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <GridLabelStrip label={s.label} names={BANKS} value={2} labels={LABELS} />
          <GridLabelStrip label={s.label} names={BANKS} value={9} labels={LABELS} variant="bone" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <GridLabelStrip label={s.label} names={BANKS} labels={LABELS} size="small" />
          <GridLabelStrip label={s.label} names={BANKS} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
