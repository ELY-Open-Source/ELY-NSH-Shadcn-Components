import { View } from "nsh";
import { ColorPicker } from "ely/shadcn";
import { copy } from "../copy/editors";
import { Section } from "../section";

const c = copy.colorpicker;
const LABELS = [c.hex, c.rgb, c.hsl, c.alpha, c.eyedropper_a11y, c.swatches_a11y, c.contrast, c.contrast_pass, c.contrast_fail];

/** 0260 ColorPicker: the sample swells as a drag ends; the contrast badge reads the color against the card. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <ColorPicker label={c.label} value="#E8501F" labels={LABELS} />
          <ColorPicker label={c.label} value="#1F6FE8" labels={LABELS} variant="compact" />
        </View>
      </Section>
    </View>
  );
}
