import { View } from "nsh";
import { PushEncoder } from "ely/shadcn";
import { copy } from "../copy/controls";
import { Section } from "../section";

const p = copy.pushencoder;
const PRESETS = p.options.split(" | ");
const LABELS = [p.push, p.readout];

/** 0312 PushEncoder: turn it to scroll the presets, press it to load the one in the middle. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-12">
          <PushEncoder label={p.label} options={PRESETS} labels={LABELS} value={2} />
          <PushEncoder label={p.label} options={PRESETS} labels={LABELS} value={3} variant="plain" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-8">
          <PushEncoder label={p.label} options={PRESETS} labels={LABELS} size="small" />
          <PushEncoder label={p.label} options={PRESETS} labels={LABELS} value={4} size="large" />
        </View>
      </Section>
    </View>
  );
}
