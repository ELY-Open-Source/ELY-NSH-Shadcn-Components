import { View } from "nsh";
import { EndlessEncoder } from "ely/shadcn";
import { copy } from "../copy/controls";
import { Section } from "../section";

const e = copy.encoder;
const PARAMS = e.params.split(" | ");

/** 0302 EndlessEncoder: turn it either way without end; every click is the next item of the list. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-12">
          <EndlessEncoder label={e.label} items={PARAMS} readout="{value}" />
          <EndlessEncoder label={e.label} items={PARAMS} value={2} readout="{value}" variant="bare" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-end gap-12">
          <EndlessEncoder label={e.label} items={PARAMS} value={3} readout="{value}" size="small" />
          <EndlessEncoder label={e.label} items={PARAMS} value={4} readout="{value}" />
          <EndlessEncoder label={e.label} items={PARAMS} value={5} readout="{value}" size="large" />
        </View>
      </Section>
    </View>
  );
}
