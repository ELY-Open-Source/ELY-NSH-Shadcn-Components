import { View } from "nsh";
import { Button, Frame, Image } from "ely/shadcn";
import { Grid } from "../../ely/aliases";
import store from "../assets/site-store.webp?url";
import { copy } from "../copy/layout";
import { Section } from "../section";

/** 0110 Frame: a border with the address of what it embeds, or a quiet ground for an example. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <Grid size="large">
          <Frame tag="acme-web.example.com">
            <Image src={store} ratio={16 / 9} />
          </Frame>
          <Frame variant="muted">
            <View class="min-h-48 flex-1 items-center justify-center">
              <Button label={copy.frame.action} />
            </View>
          </Frame>
        </Grid>
      </Section>
    </View>
  );
}
