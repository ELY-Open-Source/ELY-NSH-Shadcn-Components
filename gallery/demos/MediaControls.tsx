import { signal, View } from "nsh";
import { MediaControls } from "ely/shadcn";
import { copy } from "../copy/playback";
import { Section } from "../section";

const LABELS = [
  copy.mediacontrols.play_a11y,
  copy.mediacontrols.pause_a11y,
  copy.mediacontrols.back_a11y,
  copy.mediacontrols.forward_a11y,
  copy.mediacontrols.settings_a11y,
  copy.scrubber.seek_a11y,
];

/** 0243 MediaControls: on the page, on a surface of their own, and where there is less room. */
export function Demo() {
  const playing = signal(false);
  const at = signal(42);
  const controls = (variant?: "float") => (
    <MediaControls
      label={copy.mediacontrols.label}
      playing={playing()}
      at={at()}
      duration={222}
      buffered={120}
      labels={LABELS}
      variant={variant}
      onPlay={(e) => playing.set(e.playing)}
      onSeek={({ value }) => at.set(value)}
    />
  );
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-xl gap-6">
          {controls()}
          {controls("float")}
          <View class="w-full max-w-sm">{controls("float")}</View>
        </View>
      </Section>
    </View>
  );
}
