import { signal, View } from "nsh";
import { Frame, Image, LoadingButton } from "ely/shadcn";
import { Grid } from "../../ely/aliases";
import store from "../assets/site-store.webp?url";
import { copy as buttons } from "../copy/buttons";
import { copy } from "../copy/layout";
import { Section } from "../section";

const WORK_MS = 2500;

/** 0110 Frame: a border with the address of what it embeds, or a quiet ground for an example. */
export function Demo() {
  const working = signal(false);
  const work = () => {
    working.set(true);
    setTimeout(() => working.set(false), WORK_MS);
  };
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <Grid size="large">
          <Frame tag="acme-web.example.com">
            <Image src={store} ratio={16 / 9} />
          </Frame>
          <Frame variant="muted">
            <View class="min-h-48 flex-1 items-center justify-center">
              <LoadingButton label={working() ? buttons.loading.deploying : copy.frame.action} loading={working()} onPress={work} />
            </View>
          </Frame>
        </Grid>
      </Section>
    </View>
  );
}
