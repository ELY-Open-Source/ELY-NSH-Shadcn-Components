import { Text, View } from "nsh";
import { Image } from "ely/shadcn";
import { Grid } from "../../ely/aliases";
import launch from "../assets/site-launch.webp?url";
import { copy } from "../copy/media";
import { Section } from "../section";

/** 0087 Image: cropped to its ratio, whole on a muted ground, or flush in a card; a few words stand in for a picture that cannot load. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <Grid columns={3} size="large">
          <Image src={launch} alt={copy.image.alt} caption={copy.image.caption} ratio={1.2} />
          <Image src={launch} alt={copy.image.alt} caption={copy.image.caption} ratio={1.2} variant="contain" />
          <View class="self-start overflow-hidden rounded-xl border border-border">
            <Image src={launch} alt={copy.image.alt} ratio={1.5} variant="bleed" />
            <Text class="border-t border-border p-3 text-sm font-medium text-foreground">acme-web</Text>
          </View>
        </Grid>
      </Section>
      <Section title={copy.sections.states}>
        <View class="w-full max-w-xs">
          <Image src="" alt={copy.image.broken_alt} fallback={copy.image.fallback} />
        </View>
      </Section>
    </View>
  );
}
