import { View } from "nsh";
import { VideoFrame } from "ely/shadcn";
import scope from "../assets/scope.mp4";
import { copy } from "../copy/media";
import { Section } from "../section";

/** 0096 VideoFrame: the feed plays muted; the key pauses it, the tag and the blinking dot follow. */
export function Demo() {
  const frame = (variant?: "bare") => (
    <VideoFrame
      src={scope}
      title={copy.video.title}
      timecode={copy.video.timecode}
      live={copy.video.live}
      paused={copy.video.paused}
      play={copy.video.play}
      pause={copy.video.pause}
      variant={variant}
    />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {frame()}
          {frame("bare")}
        </View>
      </Section>
    </View>
  );
}
