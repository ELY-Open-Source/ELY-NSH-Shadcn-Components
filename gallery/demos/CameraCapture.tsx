import { signal, View } from "nsh";
import { CameraCapture } from "ely/shadcn";
import scope from "../assets/scope.mp4";
import { copy } from "../copy/playback";
import { Section } from "../section";

const c = copy.camera;
const LABELS = [c.capture_a11y, c.switch_a11y, c.flash_on_a11y, c.flash_off_a11y, c.flash_auto_a11y, c.unavailable_title, c.unavailable_body];

/** 0244 CameraCapture: tap to set focus; the shutter blinks and counts; with no feed the plate says so. */
export function Demo() {
  const flash = signal(0);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <CameraCapture label={c.label} src={scope} labels={LABELS} value={flash()} onFlash={({ mode }) => flash.set(mode)} />
          <CameraCapture label={c.label} src={scope} labels={LABELS} variant="scan" />
          <CameraCapture label={c.label} labels={LABELS} />
        </View>
      </Section>
    </View>
  );
}
