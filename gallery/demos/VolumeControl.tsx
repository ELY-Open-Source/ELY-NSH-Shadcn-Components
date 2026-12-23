import { View } from "nsh";
import { VolumeControl } from "ely/shadcn";
import { copy } from "../copy/playback";
import { Section } from "../section";

/** 0239 VolumeControl: a track, a row of steps, and the other two sizes. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <VolumeControl label={copy.volume.label} value={0.62} mute={copy.volume.mute_a11y} unmute={copy.volume.unmute_a11y} />
          <VolumeControl label={copy.volume.label} value={0.75} mute={copy.volume.mute_a11y} unmute={copy.volume.unmute_a11y} variant="meter" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <VolumeControl label={copy.volume.label} value={0.4} mute={copy.volume.mute_a11y} unmute={copy.volume.unmute_a11y} size="small" />
          <VolumeControl label={copy.volume.label} value={0.4} mute={copy.volume.mute_a11y} unmute={copy.volume.unmute_a11y} size="large" />
        </View>
      </Section>
    </View>
  );
}
