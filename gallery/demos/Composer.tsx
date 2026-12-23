import { View } from "nsh";
import { Composer } from "ely/shadcn";
import { copy } from "../copy/communication";
import { Section } from "../section";

const c = copy.composer;
const LABELS = [c.send_a11y, c.attach_a11y, c.emoji_a11y, c.count, c.send];

/** 0271 Composer: the send key fills vermilion once there is text; the glyph flies off as the message goes; the count turns red past the limit. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <Composer label={c.label} placeholder={c.placeholder} labels={LABELS} />
          <Composer label={c.label} placeholder={c.placeholder} max={80} labels={LABELS} variant="card" />
        </View>
      </Section>
    </View>
  );
}
