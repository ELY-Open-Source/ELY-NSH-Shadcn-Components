import { View } from "nsh";
import { ImageGallery } from "ely/shadcn";
import blog from "../assets/site-blog.webp?url";
import dashboard from "../assets/site-dashboard.webp?url";
import docs from "../assets/site-docs.webp?url";
import launch from "../assets/site-launch.webp?url";
import pricing from "../assets/site-pricing.webp?url";
import signin from "../assets/site-signin.webp?url";
import status from "../assets/site-status.webp?url";
import store from "../assets/site-store.webp?url";
import { copy } from "../copy/playback";
import { Section } from "../section";

const IMAGES = [store, pricing, docs, dashboard, blog, launch, signin, status];
const CAPTIONS = copy.imagegallery.captions.split(" | ");
const LABELS = [copy.imagegallery.open_a11y, copy.imagegallery.close_a11y, copy.imagegallery.prev_a11y, copy.imagegallery.next_a11y];

/** 0236 ImageGallery: the screenshots of a deployment as a grid, and as one row to scroll. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-xl">
          <ImageGallery label={copy.imagegallery.label} images={IMAGES} captions={CAPTIONS} labels={LABELS} />
        </View>
      </Section>
      <Section title={copy.imagegallery.strip}>
        <ImageGallery label={copy.imagegallery.label} images={IMAGES} captions={CAPTIONS} labels={LABELS} variant="strip" />
      </Section>
    </View>
  );
}
