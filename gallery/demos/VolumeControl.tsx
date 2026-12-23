import { View } from "nsh";
import { VolumeControl } from "ely/shadcn";
import { copy } from "../copy/playback";
import { Section } from "../section";

const v = copy.volume;

/** 0239 VolumeControl: drag the level; the key mutes and brings it back. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <VolumeControl label={v.label} value={0.62} mute={v.mute_a11y} unmute={v.unmute_a11y} />
          <VolumeControl label={v.label} value={0.84} mute={v.mute_a11y} unmute={v.unmute_a11y} variant="meter" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <VolumeControl label={v.label} value={0.4} mute={v.mute_a11y} unmute={v.unmute_a11y} size="small" />
          <VolumeControl label={v.label} value={0.4} mute={v.mute_a11y} unmute={v.unmute_a11y} size="large" />
        </View>
      </Section>
    </View>
  );
}
