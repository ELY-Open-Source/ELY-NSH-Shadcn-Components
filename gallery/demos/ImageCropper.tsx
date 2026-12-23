import { View } from "nsh";
import { ImageCropper } from "ely/shadcn";
import launch from "../assets/site-launch.webp?url";
import signin from "../assets/site-signin.webp?url";
import { copy } from "../copy/playback";
import { Section } from "../section";

const ASPECTS = copy.cropper.aspects.split(" | ");
const LABELS = [
  copy.cropper.area_a11y,
  copy.cropper.tl_a11y,
  copy.cropper.tr_a11y,
  copy.cropper.bl_a11y,
  copy.cropper.br_a11y,
  copy.cropper.rotate,
  copy.cropper.reset,
];

/** 0237 ImageCropper: a picture for a project page, with its thirds always there or only while the frame moves. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-[22rem]">
          <ImageCropper src={launch} label={copy.cropper.label} aspects={ASPECTS} labels={LABELS} />
        </View>
      </Section>
      <Section title={copy.cropper.plain}>
        <View class="w-full max-w-[22rem]">
          <ImageCropper src={signin} label={copy.cropper.label} aspects={ASPECTS} labels={LABELS} value={[0.44, 0.06, 0.52, 0.88]} variant="plain" />
        </View>
      </Section>
    </View>
  );
}
