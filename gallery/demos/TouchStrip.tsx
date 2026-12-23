import { View } from "nsh";
import { TouchStrip } from "ely/shadcn";
import { copy } from "../copy/controls";
import { Section } from "../section";

const t = copy.touchstrip;
const MODES = t.modes.split(" | ");
const LABELS = [t.hold, t.readout];

/** 0309 TouchStrip: touch anywhere along the ribbon; pitch bend springs back to center unless held. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <TouchStrip label={t.label} modes={MODES} labels={LABELS} value={0.5} />
          <TouchStrip label={t.label} modes={MODES} labels={LABELS} value={0.3} mode={1} variant="ribbon" />
        </View>
      </Section>
    </View>
  );
}
