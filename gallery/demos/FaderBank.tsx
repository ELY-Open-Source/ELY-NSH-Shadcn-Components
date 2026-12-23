import { View } from "nsh";
import { FaderBank } from "ely/shadcn";
import { copy } from "../copy/controls";
import { Section } from "../section";

const f = copy.faderbank;
const CHANNELS = f.channels.split(" | ");
const LABELS = [f.master, f.readout];
const LEVELS = [-6, -12, 0, -3, -18, -9, 2, -24, -4];

/** 0307 FaderBank: eight channel faders and a main fader; a clip lamp lights above zero. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <FaderBank label={f.label} channels={CHANNELS} labels={LABELS} values={LEVELS} />
          <FaderBank label={f.label} channels={CHANNELS} labels={LABELS} values={LEVELS} variant="flush" size="small" />
        </View>
      </Section>
    </View>
  );
}
