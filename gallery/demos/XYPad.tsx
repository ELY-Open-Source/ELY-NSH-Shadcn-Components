import { View } from "nsh";
import { XYPad } from "ely/shadcn";
import { copy } from "../copy/controls";
import { Section } from "../section";

const x = copy.xypad;
const LABELS = [x.x_axis, x.y_axis, x.readout, x.hold];

/** 0310 XYPad: the puck follows the finger on both axes and springs back to center unless held. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <XYPad label={x.label} labels={LABELS} value={[0.5, 0.5]} />
          <XYPad label={x.label} labels={LABELS} value={[0.3, 0.7]} variant="scope" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <XYPad label={x.label} labels={LABELS} size="small" />
          <XYPad label={x.label} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
