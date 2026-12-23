import { View } from "nsh";
import { ImageCropper } from "ely/shadcn";
import panel from "../assets/panel.png?url";
import { copy } from "../copy/playback";
import { Section } from "../section";

const c = copy.cropper;
const ASPECTS = c.aspects.split(" | ");
const LABELS = [c.area_a11y, c.tl_a11y, c.tr_a11y, c.bl_a11y, c.br_a11y, c.rotate, c.reset];

/** 0237 ImageCropper: drag a corner or the frame, or focus one and use the arrow keys; an aspect locks the corners. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <ImageCropper src={panel} label={c.label} aspects={ASPECTS} labels={LABELS} />
          <ImageCropper src={panel} label={c.label} aspects={ASPECTS} labels={LABELS} variant="plain" />
        </View>
      </Section>
    </View>
  );
}
