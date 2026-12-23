import { signal, View } from "nsh";
import { Thumbnail } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import take1 from "../assets/take1.png?url";
import take2 from "../assets/take2.png?url";
import take3 from "../assets/take3.png?url";
import take4 from "../assets/take4.png?url";
import { copy, fill } from "../copy/media";
import { Section } from "../section";

const ITEMS = copy.thumb.items.split(" | ");
const SOURCES = [take1, take2, take3, take4];
const LENGTHS = [[3, 12], [2, 48], [4, 5], [5, 31]];

/** 0093 Thumbnail: press a take to snap the reticle onto it; hover lifts the picture. */
export function Demo() {
  const chosen = signal(0);
  const thumb = (i: number, variant?: "film", size?: "small" | "large") => (
    <Thumbnail
      src={SOURCES[i]}
      label={ITEMS[i]}
      duration={fill(copy.thumb.duration, { m: LENGTHS[i][0], s: String(LENGTHS[i][1]).padStart(2, "0") })}
      selected={chosen() === i}
      announce={copy.thumb.selected}
      variant={variant}
      size={size}
      onPress={() => chosen.set(i)}
    />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <View class="flex-row flex-wrap gap-2">{[0, 1, 2, 3].map((i) => thumb(i))}</View>
          <View class="flex-row flex-wrap gap-2">{[0, 1, 2, 3].map((i) => thumb(i, "film"))}</View>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          {thumb(0, undefined, "small")}
          {thumb(1, undefined, "large")}
        </HStack>
      </Section>
    </View>
  );
}
