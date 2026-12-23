import { View } from "nsh";
import { SwingControl } from "ely/shadcn";
import { copy } from "../copy/sequencing";
import { Section } from "../section";

const s = copy.swing;
const GRIDS = s.grids.split(" | ");
const LABELS = [s.readout, s.straight, s.grid];

/** 0338 SwingControl: a drag pushes every other note late, off the outline of its straight place. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.outline}>
        <SwingControl label={s.label} value={0.48} grids={GRIDS} labels={LABELS} />
      </Section>
      <Section title={copy.looks.secondary}>
        <SwingControl label={s.label} value={0} grids={GRIDS} labels={LABELS} grid={1} variant="secondary" />
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <SwingControl label={s.label} value={0.2} grids={GRIDS} labels={LABELS} size="small" />
          <SwingControl label={s.label} value={0.8} grids={GRIDS} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
