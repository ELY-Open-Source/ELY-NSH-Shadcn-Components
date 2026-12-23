import { View } from "nsh";
import { PushEncoder } from "ely/shadcn";
import { copy } from "../copy/controls";
import { Section } from "../section";

const p = copy.pushencoder;
const OPTIONS = p.options.split(" | ");
const LABELS = [p.push, p.readout];

/** 0312 PushEncoder: turn to browse the presets in the window; push to load one. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <PushEncoder label={p.label} options={OPTIONS} labels={LABELS} />
          <PushEncoder label={p.label} options={OPTIONS} labels={LABELS} value={3} variant="panel" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <PushEncoder label={p.label} options={OPTIONS} labels={LABELS} size="small" />
          <PushEncoder label={p.label} options={OPTIONS} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
