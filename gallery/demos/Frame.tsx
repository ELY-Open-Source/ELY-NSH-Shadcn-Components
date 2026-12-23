import { signal, View } from "nsh";
import { Frame, Image, LoadingButton } from "ely/shadcn";
import { Grid } from "../../ely/aliases";
import panel from "../assets/panel.png?url";
import { copy as buttons } from "../copy/buttons";
import { copy } from "../copy/layout";
import { Section } from "../section";

/** 0110 Frame: a border with the address of what it embeds, or a quiet ground for an example. */
export function Demo() {
  const working = signal(false);
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <Grid size="large">
          <Frame tag="acme-web.example.com">
            <Image src={panel} />
          </Frame>
          <Frame variant="muted">
            <View class="min-h-48 flex-1 items-center justify-center">
              <LoadingButton label={working() ? buttons.loading.deploying : copy.frame.action} loading={working()} onPress={() => working.set(true)} />
            </View>
          </Frame>
        </Grid>
      </Section>
    </View>
  );
}
