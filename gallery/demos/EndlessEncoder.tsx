import { View } from "nsh";
import { EndlessEncoder } from "ely/shadcn";
import { copy } from "../copy/controls";
import { Section } from "../section";

const e = copy.encoder;
const PARAMS = e.params.split(" | ");

/** 0302 EndlessEncoder: drag up or down without end; each detent steps the parameter ring and lights the chase lamps. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <EndlessEncoder label={e.label} items={PARAMS} readout={e.readout} />
          <EndlessEncoder label={e.label} items={PARAMS} readout={e.readout} value={2} variant="bare" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <EndlessEncoder label={e.label} items={PARAMS} readout={e.readout} size="small" />
          <EndlessEncoder label={e.label} items={PARAMS} readout={e.readout} size="large" />
        </View>
      </Section>
    </View>
  );
}
