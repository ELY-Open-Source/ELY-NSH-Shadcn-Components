import { View } from "nsh";
import { Goniometer } from "ely/shadcn";
import { copy } from "../copy/signal";
import { Section } from "../section";

const s = copy.gonio;
const LABELS = [s.left, s.right, s.correlation, s.readout, s.mono];

/** 0350 Goniometer: the stereo cloud breathes and sways, the needle trembles; below zero the warning blinks. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-4">
          <Goniometer label={s.label} value={0.62} labels={LABELS} />
          <Goniometer label={s.label} value={-0.35} labels={LABELS} variant="outline" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap gap-4">
          <Goniometer label={s.label} value={0.95} level={0.5} labels={LABELS} size="small" />
          <Goniometer label={s.label} value={0.1} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
