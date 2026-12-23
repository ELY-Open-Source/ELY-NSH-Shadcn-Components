import { View } from "nsh";
import { TouchStrip } from "ely/shadcn";
import { copy } from "../copy/controls";
import { Section } from "../section";

const t = copy.touchstrip;
const MODES = t.modes.split(" | ");
const LABELS = [t.hold, t.readout];

/** 0309 TouchStrip: touch it anywhere; pitch bend springs back to the middle unless held. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-lg gap-10">
          <TouchStrip label={t.label} modes={MODES} labels={LABELS} value={0.68} />
          <TouchStrip label={t.label} modes={MODES} labels={LABELS} value={0.4} mode={1} variant="ribbon" />
        </View>
      </Section>
    </View>
  );
}
