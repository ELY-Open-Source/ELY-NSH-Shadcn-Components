import { View } from "nsh";
import { Crossfader } from "ely/shadcn";
import { copy } from "../copy/controls";
import { Section } from "../section";

const c = copy.crossfader;
const LABELS = [c.left, c.right, c.center_a11y];
const CURVES = c.curves.split(" | ");

/** 0306 Crossfader: the cap blends deck A into deck B along the chosen curve and settles on the center detent. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <Crossfader label={c.label} labels={LABELS} curves={CURVES} />
          <Crossfader label={c.label} labels={LABELS} curves={CURVES} value={-0.5} curve={1} variant="plate" />
        </View>
      </Section>
    </View>
  );
}
