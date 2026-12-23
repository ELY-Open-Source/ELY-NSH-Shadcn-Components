import { cleanup, signal, View } from "nsh";
import { ParameterReadout } from "ely/shadcn";
import { copy } from "../copy/displays";
import { Section } from "../section";

const p = copy.paramreadout;
const NAMES = p.names.split(" | ");
const LABELS = [p.readout, p.edited];
const SAVED = [0.62, 0.3, 0.15, 0.05, 0.4, 1];
const TURNED = [0.62, 0.7, 0.78, 0.7];

/** 0330 ParameterReadout: press it for the next parameter; a line on the bar marks the saved value. */
export function Demo() {
  const beat = signal(0);
  const timer = setInterval(() => beat.set((beat() + 1) % TURNED.length), 1400);
  cleanup(() => clearInterval(timer));
  const values = () => [TURNED[beat()], ...SAVED.slice(1)];
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-6">
          <ParameterReadout label={p.label} names={NAMES} values={values()} stored={SAVED} labels={LABELS} />
          <ParameterReadout label={p.label} names={NAMES} values={SAVED} stored={SAVED} value={1} labels={LABELS} variant="filled" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <ParameterReadout label={p.label} names={NAMES} values={values()} stored={SAVED} labels={LABELS} size="small" />
          <ParameterReadout label={p.label} names={NAMES} values={values()} stored={SAVED} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
