import { signal, View } from "nsh";
import { Carousel } from "ely/shadcn";
import take1 from "../assets/take1.png?url";
import take2 from "../assets/take2.png?url";
import take3 from "../assets/take3.png?url";
import take4 from "../assets/take4.png?url";
import panel from "../assets/panel.png?url";
import { copy } from "../copy/playback";
import { Section } from "../section";

const c = copy.carousel;
const IMAGES = [panel, take1, take2, take3, take4];
const CAPTIONS = c.captions.split(" | ");
const LABELS = [c.prev_a11y, c.next_a11y, c.position_a11y];

/** 0235 Carousel: swipe or use the keys; the caption tag slides in when a slide lands. */
export function Demo() {
  const at = signal(0);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <Carousel label={c.label} images={IMAGES} captions={CAPTIONS} value={at()} labels={LABELS} onChange={({ index }) => at.set(index)} />
          <Carousel label={c.label} images={IMAGES} captions={CAPTIONS} labels={LABELS} variant="peek" />
        </View>
      </Section>
    </View>
  );
}
