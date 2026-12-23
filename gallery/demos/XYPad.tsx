import { View } from "nsh";
import { XYPad } from "ely/shadcn";
import { copy } from "../copy/controls";
import { Section } from "../section";

const x = copy.xypad;
const LABELS = [x.x_axis, x.y_axis, x.readout, x.hold];

/** 0310 XYPad: the puck follows the finger on both axes and springs back to the middle unless held. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-12">
          <XYPad label={x.label} labels={LABELS} value={[0.68, 0.72]} />
          <XYPad label={x.label} labels={LABELS} value={[0.3, 0.45]} variant="filled" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-start gap-12">
          <XYPad label={x.label} labels={LABELS} size="small" />
          <XYPad label={x.label} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
