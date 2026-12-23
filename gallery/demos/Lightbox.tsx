import { signal, View } from "nsh";
import { Button, Lightbox } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import dashboard from "../assets/site-dashboard.webp?url";
import pricing from "../assets/site-pricing.webp?url";
import store from "../assets/site-store.webp?url";
import { copy } from "../copy/overlays";
import { Section } from "../section";

const IMAGES = [store, pricing, dashboard];
const CAPTIONS = copy.lightbox.captions.split(" | ");
const CONTROLS = [copy.lightbox.prev_a11y, copy.lightbox.next_a11y, copy.lightbox.close_a11y];

/** 0188 Lightbox: three screenshots on black, and over the page. */
export function Demo() {
  const open = signal<"default" | "blur" | null>(null);
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <HStack>
          <Button label={copy.lightbox.open} variant="outline" onPress={() => open.set("default")} />
          <Button label={copy.lightbox.open_blur} variant="outline" onPress={() => open.set("blur")} />
        </HStack>
      </Section>
      <Lightbox open={open() === "default"} images={IMAGES} captions={CAPTIONS} controls={CONTROLS} counter={copy.lightbox.counter} onClose={() => open.set(null)} />
      <Lightbox open={open() === "blur"} images={IMAGES} captions={CAPTIONS} controls={CONTROLS} counter={copy.lightbox.counter} variant="blur" onClose={() => open.set(null)} />
    </View>
  );
}
