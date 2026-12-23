import { View } from "nsh";
import { SwingControl } from "ely/shadcn";
import { copy } from "../copy/sequencing";
import { Section } from "../section";

const s = copy.swing;
const GRIDS = s.grids.split(" | ");
const LABELS = [s.readout, s.straight];

/** 0338 SwingControl: a drag pushes every offbeat late; the readout counts the swing. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <SwingControl label={s.label} value={0.48} grids={GRIDS} labels={LABELS} />
          <SwingControl label={s.label} grids={GRIDS} grid={1} labels={LABELS} variant="ink" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <SwingControl label={s.label} value={0.2} grids={GRIDS} labels={LABELS} size="small" />
          <SwingControl label={s.label} value={0.8} grids={GRIDS} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
