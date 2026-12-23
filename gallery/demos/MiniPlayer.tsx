import { signal, View } from "nsh";
import { Button, Image, MiniPlayer } from "ely/shadcn";
import cover from "../assets/episode.webp?url";
import docs from "../assets/site-docs.webp?url";
import { copy } from "../copy/playback";
import { Section } from "../section";

const LABELS = [copy.mediacontrols.play_a11y, copy.mediacontrols.pause_a11y, copy.miniplayer.expand_a11y, copy.miniplayer.close_a11y];

/** 0233 MiniPlayer: at the foot of a page being read, and as a card. */
export function Demo() {
  const playing = signal(false);
  const open = signal(true);
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap items-end gap-6">
          <View class="min-w-64 flex-1 overflow-hidden rounded-xl border border-border">
            <Image src={docs} ratio={16 / 9} variant="bleed" />
            <If when={open()} else={<Button class="m-2 self-start" label={copy.miniplayer.reopen} variant="outline" onPress={() => open.set(true)} />}>
              <MiniPlayer src={cover} title={copy.audioplayer.title} progress={0.38} playing={playing()} labels={LABELS} onPlay={(e) => playing.set(e.playing)} onClose={() => open.set(false)} />
            </If>
          </View>
          <MiniPlayer src={cover} title={copy.audioplayer.title} progress={0.38} playing={playing()} labels={LABELS} variant="card" onPlay={(e) => playing.set(e.playing)} />
        </View>
      </Section>
    </View>
  );
}
