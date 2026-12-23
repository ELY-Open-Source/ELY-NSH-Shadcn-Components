import { View } from "nsh";
import { ArpeggiatorPanel } from "ely/shadcn";
import { copy } from "../copy/sequencing";
import { Section } from "../section";

const a = copy.arp;
const MODES = a.modes.split(" | ");
const RATES = a.rates.split(" | ");
const LABELS = [a.octaves, a.gate, a.latch, a.mode, a.rate];

/** 0335 ArpeggiatorPanel: the drawing follows the controls and steps through its notes at the rate. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <ArpeggiatorPanel label={a.label} modes={MODES} rates={RATES} values={[0, 1, 2, 0.5]} labels={LABELS} />
      </Section>
      <Section title={copy.looks.plain}>
        <ArpeggiatorPanel label={a.label} modes={MODES} rates={RATES} values={[2, 2, 3, 0.8]} labels={LABELS} variant="plain" />
      </Section>
      <Section title={copy.sections.sizes}>
        <ArpeggiatorPanel label={a.label} modes={MODES} rates={RATES} values={[1, 0, 1, 0.3]} labels={LABELS} size="small" />
      </Section>
    </View>
  );
}
