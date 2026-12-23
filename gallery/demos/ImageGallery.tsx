import { View } from "nsh";
import { ImageGallery } from "ely/shadcn";
import take1 from "../assets/take1.png?url";
import take2 from "../assets/take2.png?url";
import take3 from "../assets/take3.png?url";
import take4 from "../assets/take4.png?url";
import panel from "../assets/panel.png?url";
import { copy } from "../copy/playback";
import { Section } from "../section";

const g = copy.imagegallery;
const IMAGES = [panel, take1, take2, take3, take4, take1, take2, take3];
const CAPTIONS = g.captions.split(" | ");
const LABELS = [g.open_a11y, g.close_a11y, g.prev_a11y, g.next_a11y];

/** 0236 ImageGallery: hover lifts the caption; a press opens the plate in the lightbox. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <ImageGallery label={g.label} images={IMAGES} captions={CAPTIONS} labels={LABELS} />
          <ImageGallery label={g.label} images={IMAGES} captions={CAPTIONS} labels={LABELS} variant="strip" />
        </View>
      </Section>
    </View>
  );
}
