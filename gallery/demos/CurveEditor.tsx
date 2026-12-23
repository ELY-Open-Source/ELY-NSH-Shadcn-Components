import { View } from "nsh";
import { CurveEditor } from "ely/shadcn";
import { copy } from "../copy/editors";
import { Section } from "../section";

const c = copy.curve;
const PRESETS = c.presets.split(" | ");
const LABELS = [c.input, c.output, c.add_a11y, c.remove_a11y, c.point_a11y];
const ROLLOUT = [0, 0, 0.3, 0.08, 0.6, 0.72, 1, 1];

/** 0261 CurveEditor: press the plot for a new point, drag it, or start from a preset. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <CurveEditor label={c.label} points={ROLLOUT} presets={PRESETS} labels={LABELS} />
      </Section>
      <Section title={copy.looks.dots}>
        <CurveEditor label={c.label} points={[0, 0, 0.5, 0.8, 1, 1]} presets={PRESETS} labels={LABELS} variant="dots" />
      </Section>
      <Section title={copy.sections.sizes}>
        <CurveEditor label={c.label} points={ROLLOUT} presets={PRESETS} labels={LABELS} size="small" />
      </Section>
    </View>
  );
}
