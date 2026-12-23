import { cleanup, signal, View } from "nsh";
import { ParameterReadout } from "ely/shadcn";
import { copy } from "../copy/displays";
import { Section } from "../section";

const p = copy.paramreadout;
const NAMES = p.names.split(" | ");
const STORED = [0.62, 0.3, 0.15, 0.05, 0.4, 1];
const LABELS = [p.readout, p.edited];

/** 0330 ParameterReadout: a new parameter slides in from its side; the bar glides; EDITED lights while the value differs from the stored one. */
export function Demo() {
  const level = signal(STORED.map((v, i) => (i === 0 ? Math.random() : v)));
  const timer = setInterval(() => level.set(STORED.map((v, i) => (i === 0 ? Math.random() : v))), 1800);
  cleanup(() => clearInterval(timer));
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <ParameterReadout label={p.label} names={NAMES} values={level()} stored={STORED} labels={LABELS} />
          <ParameterReadout label={p.label} names={NAMES} values={STORED} stored={STORED} value={2} labels={LABELS} variant="paper" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <ParameterReadout label={p.label} names={NAMES} values={STORED} stored={STORED} value={4} labels={LABELS} size="small" />
          <ParameterReadout label={p.label} names={NAMES} values={level()} stored={STORED} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
