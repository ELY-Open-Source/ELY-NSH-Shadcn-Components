import { signal, View } from "nsh";
import { Button, CallControls } from "ely/shadcn";
import { copy } from "../copy/communication";
import { Section } from "../section";

const c = copy.call;
const LABELS = [c.mute_a11y, c.unmute_a11y, c.camera_off_a11y, c.camera_on_a11y, c.share_a11y, c.stop_share_a11y, c.end, "", c.live];

/** 0280 CallControls: a bar under the call, or a pill over it. */
export function Demo() {
  const left = signal(false);
  return (
    <View class="w-full max-w-xl gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {left() ? <Button label={copy.comments.reopen} variant="outline" onPress={() => left.set(false)} /> : <CallControls label={c.label} labels={LABELS} onEnd={() => left.set(true)} />}
          <CallControls label={c.label} labels={[...LABELS.slice(0, 6), "", "", c.live]} variant="floating" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="items-start gap-4">
          {(["small", "default", "large"] as const).map((size) => (
            <CallControls label={c.label} labels={[...LABELS.slice(0, 6), "", "", c.live]} variant="floating" size={size} />
          ))}
        </View>
      </Section>
    </View>
  );
}
