import { View } from "nsh";
import { ArpeggiatorPanel } from "ely/shadcn";
import { copy } from "../copy/sequencing";
import { Section } from "../section";

const a = copy.arp;
const MODES = a.modes.split(" | ");
const RATES = a.rates.split(" | ");
const LABELS = [a.octaves, a.gate, a.latch];

/** 0335 ArpeggiatorPanel: the preview redraws the arpeggio as the controls move, and its playhead steps at the rate. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <ArpeggiatorPanel label={a.label} modes={MODES} rates={RATES} values={[0, 1, 2, 0.5]} labels={LABELS} />
          <ArpeggiatorPanel label={a.label} modes={MODES} rates={RATES} values={[2, 2, 3, 0.8]} labels={LABELS} variant="ink" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <ArpeggiatorPanel label={a.label} modes={MODES} rates={RATES} values={[1, 0, 1, 0.3]} labels={LABELS} size="small" />
        </View>
      </Section>
    </View>
  );
}
