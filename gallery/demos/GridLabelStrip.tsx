import { View } from "nsh";
import { GridLabelStrip } from "ely/shadcn";
import { copy } from "../copy/panels";
import { copy as sequencing } from "../copy/sequencing";
import { Section } from "../section";

const s = copy.gridlabel;
const { looks } = sequencing;
const NAMES = s.names.split(" | ");
const BANKS = [...NAMES, ...NAMES.slice().reverse()];
const LABELS = [s.bank, s.prev_a11y, s.next_a11y];

/** 0357 GridLabelStrip: tap a name to choose it; with another bank the names change one after the other. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={looks.outline}>
        <GridLabelStrip label={s.label} names={BANKS} value={2} labels={LABELS} />
      </Section>
      <Section title={looks.secondary}>
        <GridLabelStrip label={s.label} names={BANKS} value={9} labels={LABELS} variant="secondary" />
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <GridLabelStrip label={s.label} names={BANKS} labels={LABELS} size="small" />
          <GridLabelStrip label={s.label} names={BANKS} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
