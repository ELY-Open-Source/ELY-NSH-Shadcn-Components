import { View } from "nsh";
import { JogWheel } from "ely/shadcn";
import { copy } from "../copy/controls";
import { Section } from "../section";

const j = copy.jogwheel;
const MODES = j.modes.split(" | ");

/** 0308 JogWheel: a fling coasts frame by frame; scrub mode steps ten at a time. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <JogWheel label={j.label} modes={MODES} readout={j.readout} />
          <JogWheel label={j.label} modes={MODES} readout={j.readout} value={240} mode={1} variant="ink" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <JogWheel label={j.label} modes={MODES} readout={j.readout} size="small" />
          <JogWheel label={j.label} modes={MODES} readout={j.readout} size="large" />
        </View>
      </Section>
    </View>
  );
}
