import { View } from "nsh";
import { CurveEditor } from "ely/shadcn";
import { copy } from "../copy/editors";
import { Section } from "../section";

const c = copy.curve;
const LABELS = [c.input, c.output, c.add_a11y, c.remove_a11y, c.point_a11y];

/** 0261 CurveEditor: handles glide to a preset; a dragged handle pulls crosshairs to both rulers. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <CurveEditor label={c.label} presets={c.presets.split(" | ")} labels={LABELS} />
          <CurveEditor label={c.label} presets={c.presets.split(" | ")} labels={LABELS} variant="dots" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <CurveEditor label={c.label} presets={c.presets.split(" | ")} labels={LABELS} size="small" />
      </Section>
    </View>
  );
}
