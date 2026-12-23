import { View } from "nsh";
import { CallControls } from "ely/shadcn";
import { copy } from "../copy/communication";
import { Section } from "../section";

const c = copy.call;
const LABELS = [c.mute_a11y, c.unmute_a11y, c.camera_off_a11y, c.camera_on_a11y, c.share_a11y, c.stop_share_a11y, c.end, c.more_a11y, c.live];

/** 0280 CallControls: a toggled key flips to ink with a quick turn; the live lamp beats each second; the end key opens its word on hover. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <CallControls label={c.label} labels={LABELS} />
          <CallControls label={c.label} labels={LABELS} variant="floating" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <CallControls label={c.label} labels={LABELS} size="small" />
          <CallControls label={c.label} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
