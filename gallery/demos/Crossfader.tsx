import { View } from "nsh";
import { Crossfader } from "ely/shadcn";
import { copy } from "../copy/controls";
import { Section } from "../section";

const c = copy.crossfader;
const LABELS = [c.left, c.right, c.center_a11y];
const CURVES = c.curves.split(" | ");

/** 0306 Crossfader: the cap blends deck A into deck B along the chosen curve and clicks into the middle. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-md gap-10">
          <Crossfader label={c.label} labels={LABELS} curves={CURVES} value={-0.3} />
          <Crossfader label={c.label} labels={LABELS} curves={CURVES} value={0.95} curve={1} variant="filled" />
        </View>
      </Section>
    </View>
  );
}
