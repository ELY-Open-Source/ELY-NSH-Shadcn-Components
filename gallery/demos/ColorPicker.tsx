import { View } from "nsh";
import { ColorPicker } from "ely/shadcn";
import { copy } from "../copy/editors";
import { Section } from "../section";

const c = copy.colorpicker;
const LABELS = [c.hex, c.rgb, c.hsl, c.alpha, c.eyedropper_a11y, c.swatches_a11y, c.contrast, c.contrast_pass, c.contrast_fail];

/** 0260 ColorPicker: drag, type or take a swatch; the badge says whether text in the color reads on a card. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <View class="w-full max-w-xs">
          <ColorPicker label={c.label} value="#2563eb" labels={LABELS} />
        </View>
      </Section>
      <Section title={copy.looks.compact}>
        <View class="w-full max-w-xs">
          <ColorPicker label={c.label} value="#f59e0b" labels={LABELS} variant="compact" />
        </View>
      </Section>
    </View>
  );
}
