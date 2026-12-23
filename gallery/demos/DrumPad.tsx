import { View } from "nsh";
import { DrumPad } from "ely/shadcn";
import { copy } from "../copy/controls";
import { Section } from "../section";

const d = copy.drumpad;
const PADS = d.pads.split(" | ");
const LABELS = [d.velocity, ""];

/** 0313 DrumPad: a pad fires on touch-down; hits nearer the middle play harder and ring out. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <DrumPad pads={PADS} labels={LABELS} />
          <DrumPad pads={PADS} labels={LABELS} variant="filled" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <DrumPad pads={PADS} labels={LABELS} size="small" />
          <DrumPad pads={PADS} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
