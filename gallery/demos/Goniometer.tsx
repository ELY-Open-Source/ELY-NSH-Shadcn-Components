import { View } from "nsh";
import { Goniometer } from "ely/shadcn";
import { copy } from "../copy/signal";
import { Section } from "../section";

const s = copy.gonio;
const LABELS = [s.left, s.right, s.correlation, s.readout, s.mono];

/** 0350 Goniometer: the cloud narrows to a line as the channels agree; below zero the warning blinks. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <Goniometer label={s.label} value={0.62} labels={LABELS} />
      </Section>
      <Section title={copy.looks.secondary}>
        <Goniometer label={s.label} value={-0.35} labels={LABELS} variant="secondary" />
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-start gap-6">
          <Goniometer label={s.label} value={0.95} level={0.5} labels={LABELS} size="small" />
          <Goniometer label={s.label} value={0.1} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
