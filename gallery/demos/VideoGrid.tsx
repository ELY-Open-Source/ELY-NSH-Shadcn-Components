import { signal, View } from "nsh";
import { CallControls, VideoGrid } from "ely/shadcn";
import { copy } from "../copy/communication";
import { Section } from "../section";

const c = copy.call;
const LABELS = [c.muted_a11y, c.speaking_a11y, c.pin, c.unpin, c.more];
const NAMES = ["Mira Tanaka", "Jonas Lind", "Devon Chen", "Ravi Patel", "Claire Vogel", "Sora Kato"];
const CONTROLS = [c.mute_a11y, c.unmute_a11y, c.camera_off_a11y, c.camera_on_a11y, c.share_a11y, c.stop_share_a11y];

/** 0281 VideoGrid: pin someone to put them first; mute yourself below. */
export function Demo() {
  const muted = signal([2, 4]);
  return (
    <View class="w-full max-w-2xl gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-3">
          <VideoGrid label={c.grid_label} names={NAMES} muted={muted()} speaker={1} labels={LABELS} max={6} />
          <CallControls label={c.label} labels={CONTROLS} variant="floating" onMute={({ on }) => muted.set(on ? [0, 2, 4] : [2, 4])} />
        </View>
      </Section>
      <Section title={copy.looks.spotlight}>
        <VideoGrid label={c.grid_label} names={NAMES} muted={[2]} speaker={3} labels={LABELS} max={4} variant="spotlight" />
      </Section>
    </View>
  );
}
