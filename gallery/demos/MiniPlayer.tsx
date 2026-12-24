import { signal, View } from "nsh";
import { AudioPlayer, Button, Image, MiniPlayer } from "ely/shadcn";
import episode from "../assets/episode.mp3";
import cover from "../assets/episode.webp?url";
import docs from "../assets/site-docs.webp?url";
import { copy } from "../copy/playback";
import { Section } from "../section";

const LABELS = [copy.mediacontrols.play_a11y, copy.mediacontrols.pause_a11y, copy.miniplayer.expand_a11y, copy.miniplayer.close_a11y];

const FULL = [
  copy.audioplayer.play_a11y,
  copy.audioplayer.pause_a11y,
  "",
  "",
  copy.audioplayer.seek_a11y,
  copy.audioplayer.elapsed_a11y,
  copy.audioplayer.remaining_a11y,
  copy.audioplayer.loop_on_a11y,
  copy.audioplayer.loop_off_a11y,
];

/** 0233 MiniPlayer: at the foot of a page being read, and as a card; either gives way to the full player. */
export function Demo() {
  const playing = signal(false);
  const open = signal(true);
  const card = signal(true);
  const full = signal(false);
  // Each player starts paused: the full one plays for itself and stops when it goes.
  const expand = (next: boolean) => {
    playing.set(false);
    full.set(next);
  };
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <If
          when={full()}
          else={
            <View class="flex-row flex-wrap items-end gap-6">
              <View class="min-w-64 flex-1 overflow-hidden rounded-xl border border-border">
                <Image src={docs} ratio={16 / 9} variant="bleed" />
                <If when={open()} else={<Button class="m-2 self-start" label={copy.miniplayer.reopen} variant="outline" onPress={() => open.set(true)} />}>
                  <MiniPlayer src={cover} title={copy.audioplayer.title} progress={0.38} playing={playing()} labels={LABELS} onPlay={(e) => playing.set(e.playing)} onExpand={() => expand(true)} onClose={() => open.set(false)} />
                </If>
              </View>
              <If when={card()} else={<Button label={copy.miniplayer.reopen} variant="outline" onPress={() => card.set(true)} />}>
                <MiniPlayer src={cover} title={copy.audioplayer.title} progress={0.38} playing={playing()} labels={LABELS} variant="card" onPlay={(e) => playing.set(e.playing)} onExpand={() => expand(true)} onClose={() => card.set(false)} />
              </If>
            </View>
          }
        >
          <View class="w-full gap-4">
            <AudioPlayer src={episode} title={copy.audioplayer.title} source={copy.audioplayer.source} labels={FULL} />
            <Button class="self-start" label={copy.miniplayer.reopen} variant="outline" onPress={() => expand(false)} />
          </View>
        </If>
      </Section>
    </View>
  );
}
