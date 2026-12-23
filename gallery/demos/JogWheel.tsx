import { View } from "nsh";
import { JogWheel } from "ely/shadcn";
import { copy } from "../copy/controls";
import { Section } from "../section";

const j = copy.jogwheel;
const MODES = j.modes.split(" | ");

/** 0308 JogWheel: jog moves a frame a notch and coasts on after a flick; scrub moves ten. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-12">
          <JogWheel label={j.label} modes={MODES} readout={j.readout} value={1482} />
          <JogWheel label={j.label} modes={MODES} readout={j.readout} value={240} mode={1} variant="filled" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-end gap-12">
          <JogWheel label={j.label} modes={MODES} readout={j.readout} size="small" />
          <JogWheel label={j.label} modes={MODES} readout={j.readout} size="large" />
        </View>
      </Section>
    </View>
  );
}
