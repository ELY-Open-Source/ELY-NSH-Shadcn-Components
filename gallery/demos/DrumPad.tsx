import { View } from "nsh";
import { DrumPad } from "ely/shadcn";
import { copy } from "../copy/controls";
import { Section } from "../section";

const d = copy.drumpad;
const PADS = d.pads.split(" | ");

/** 0313 DrumPad: a pad fires as the finger lands, harder near its middle; with the focus on one, the number keys play too. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-lg gap-6">
          <DrumPad pads={PADS} labels={[d.velocity]} />
          <DrumPad pads={PADS} labels={[d.velocity]} variant="filled" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="w-full max-w-lg gap-6">
          <DrumPad pads={PADS} labels={[d.velocity]} size="small" />
          <DrumPad pads={PADS} labels={[d.velocity]} size="large" />
        </View>
      </Section>
    </View>
  );
}
