import { signal, View } from "nsh";
import { Carousel } from "ely/shadcn";
import blog from "../assets/site-blog.webp?url";
import dashboard from "../assets/site-dashboard.webp?url";
import docs from "../assets/site-docs.webp?url";
import launch from "../assets/site-launch.webp?url";
import store from "../assets/site-store.webp?url";
import { copy } from "../copy/playback";
import { Section } from "../section";

const IMAGES = [store, docs, dashboard, blog, launch];
const CAPTIONS = copy.carousel.captions.split(" | ");
const LABELS = [copy.carousel.prev_a11y, copy.carousel.next_a11y, copy.carousel.position_a11y];

/** 0235 Carousel: website templates one at a time, and with the next one in sight. */
export function Demo() {
  const at = signal(0);
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-md">
          <Carousel label={copy.carousel.label} images={IMAGES} captions={CAPTIONS} value={at()} labels={LABELS} onChange={({ index }) => at.set(index)} />
        </View>
      </Section>
      <Section title={copy.carousel.peek}>
        <View class="w-full max-w-xl">
          <Carousel label={copy.carousel.label} images={IMAGES} captions={CAPTIONS} labels={LABELS} variant="peek" />
        </View>
      </Section>
    </View>
  );
}
