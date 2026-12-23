import { View } from "nsh";
import { ImageCompare } from "ely/shadcn";
import take1 from "../assets/take1.png?url";
import take2 from "../assets/take2.png?url";
import { copy } from "../copy/playback";
import { Section } from "../section";

const c = copy.imagecompare;
const LABELS = [c.before, c.after, c.divider_a11y];

/** 0238 ImageCompare: drag the divider to wipe between revisions, or fade one over the other. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <ImageCompare before={take1} after={take2} labels={LABELS} />
          <ImageCompare before={take1} after={take2} labels={LABELS} variant="fade" />
        </View>
      </Section>
    </View>
  );
}
