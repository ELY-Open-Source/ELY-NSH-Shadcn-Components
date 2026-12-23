import { View } from "nsh";
import { ImageCompare } from "ely/shadcn";
import preview from "../assets/site-store-preview.webp?url";
import review from "../assets/site-store-review.webp?url";
import production from "../assets/site-store.webp?url";
import { copy } from "../copy/playback";
import { Section } from "../section";

const LABELS = [copy.imagecompare.before, copy.imagecompare.after, copy.imagecompare.divider_a11y];

/** 0238 ImageCompare: a page as it is live beside its preview, and a small change laid over it. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-xl">
          <ImageCompare before={production} after={preview} labels={LABELS} ratio={16 / 9} />
        </View>
      </Section>
      <Section title={copy.imagecompare.fade}>
        <View class="w-full max-w-xl">
          <ImageCompare before={production} after={review} labels={LABELS} ratio={16 / 9} variant="fade" />
        </View>
      </Section>
    </View>
  );
}
