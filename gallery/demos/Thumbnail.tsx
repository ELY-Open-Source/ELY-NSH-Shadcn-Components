import { signal, View } from "nsh";
import { Thumbnail } from "ely/shadcn";
import launch from "../assets/site-launch.webp?url";
import docs from "../assets/site-docs.webp?url";
import store from "../assets/site-store.webp?url";
import dashboard from "../assets/site-dashboard.webp?url";
import { copy } from "../copy/media";
import { Section } from "../section";

const NAMES = copy.thumb.items.split(" | ");
const PICTURES = [launch, docs, store, dashboard];
const LENGTHS = ["3:12", "2:48", "4:05", "5:31"];
const SIZES = ["small", "default", "large"] as const;

/** 0093 Thumbnail: press one to choose it. */
export function Demo() {
  const chosen = signal(0);
  const sized = signal(1);
  const choices = (variant?: "overlay") =>
    NAMES.map((name, i) => (
      <Thumbnail
        src={PICTURES[i]}
        label={name}
        duration={LENGTHS[i]}
        selected={chosen() === i}
        announce={copy.thumb.selected}
        variant={variant}
        size={variant ? "large" : "default"}
        onPress={() => chosen.set(i)}
      />
    ));
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <View class="flex-row flex-wrap gap-4">{choices()}</View>
          <View class="flex-row flex-wrap gap-4">{choices("overlay")}</View>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-end gap-4">
          {SIZES.map((size, i) => (
            <Thumbnail src={PICTURES[i]} label={NAMES[i]} selected={sized() === i} announce={copy.thumb.selected} size={size} onPress={() => sized.set(i)} />
          ))}
        </View>
      </Section>
    </View>
  );
}
