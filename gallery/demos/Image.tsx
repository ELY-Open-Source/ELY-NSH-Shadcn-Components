import { View } from "nsh";
import { Image } from "ely/shadcn";
import panel from "../assets/panel.png?url";
import { copy } from "../copy/media";
import { Section } from "../section";

/** 0087 Image: the hatched plate scans until the picture fades in; a broken source shows the crossed plate. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-8 px-3">
          <Image src={panel} alt={copy.image.alt} caption={copy.image.caption} />
          <Image src={panel} alt={copy.image.alt} caption={copy.image.caption} variant="contain" />
          <Image src={panel} alt={copy.image.alt} variant="bleed" ratio={2} />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="px-3">
          <Image src="asset:/gallery/assets/missing.png" alt={copy.image.broken_alt} fallback={copy.image.fallback} />
        </View>
      </Section>
    </View>
  );
}
