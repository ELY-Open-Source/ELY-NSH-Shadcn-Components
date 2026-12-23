import { View } from "nsh";
import { VideoFrame } from "ely/shadcn";
import film from "../assets/film.mp4";
import { copy } from "../copy/media";
import { Section } from "../section";

const v = copy.video;

/** 0096 VideoFrame: with corners of its own, or flush in a card. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-lg gap-6">
          <VideoFrame src={film} title={v.title} timecode="{t}" live={v.live} paused={v.paused} play={v.play} pause={v.pause} />
          <View class="overflow-hidden rounded-xl border border-border">
            <VideoFrame src={film} title={v.title} timecode="{t}" live={v.live} paused={v.paused} play={v.play} pause={v.pause} variant="bleed" />
          </View>
        </View>
      </Section>
    </View>
  );
}
