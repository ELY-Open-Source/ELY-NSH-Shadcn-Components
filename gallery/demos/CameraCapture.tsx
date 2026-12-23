import { signal, View } from "nsh";
import { CameraCapture } from "ely/shadcn";
import feed from "../assets/camera.mp4";
import { copy } from "../copy/playback";
import { Section } from "../section";

const LABELS = [
  copy.camera.capture_a11y,
  copy.camera.switch_a11y,
  copy.camera.flash_on_a11y,
  copy.camera.flash_off_a11y,
  copy.camera.flash_auto_a11y,
  copy.camera.unavailable_title,
  copy.camera.unavailable_body,
];

/** 0244 CameraCapture: to take a picture, to scan a code, and without a camera. */
export function Demo() {
  const flash = signal(0);
  return (
    <View class="gap-8">
      <Section title={copy.camera.photo}>
        <CameraCapture label={copy.camera.label} src={feed} labels={LABELS} value={flash()} onFlash={({ mode }) => flash.set(mode)} />
      </Section>
      <Section title={copy.camera.scan}>
        <CameraCapture label={copy.camera.label} src={feed} labels={LABELS} variant="scan" />
      </Section>
      <Section title={copy.sections.states}>
        <CameraCapture label={copy.camera.label} labels={LABELS} />
      </Section>
    </View>
  );
}
