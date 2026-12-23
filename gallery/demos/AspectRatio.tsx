import { Video, View } from "nsh";
import { AspectRatio, Image } from "ely/shadcn";
import { Grid } from "../../ely/aliases";
import store from "../assets/site-store.webp?url";
import film from "../assets/film.mp4";
import { copy } from "../copy/media";
import { Section } from "../section";

/** 0092 AspectRatio: whatever fills the box is clipped to its ratio, at any width. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <Grid columns={3} size="large">
          <AspectRatio ratio={16 / 9} label="16:9">
            <Video src={film} class="size-full" muted repeat />
          </AspectRatio>
          <AspectRatio ratio={4 / 3} label="4:3">
            <Image src={store} alt={copy.image.alt} ratio={4 / 3} variant="bleed" />
          </AspectRatio>
          <AspectRatio ratio={1} label="1:1">
            <Image src={store} alt={copy.image.alt} ratio={1} variant="bleed" />
          </AspectRatio>
        </Grid>
        <AspectRatio ratio={4} variant="plain">
          <Image src={store} alt={copy.image.alt} ratio={4} variant="bleed" />
        </AspectRatio>
      </Section>
    </View>
  );
}
