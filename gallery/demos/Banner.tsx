import { View } from "nsh";
import { Banner } from "ely/shadcn";
import { copy } from "../copy/overlays";
import { Section } from "../section";

/** 0192 Banner: it drops in from the top edge; the warning's hazard ladder marches along its foot. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <Banner message={copy.banner.message} action={copy.banner.action} dismiss={copy.banner.dismiss_a11y} />
          <Banner message={copy.banner.warning} action={copy.banner.warning_action} dismiss={copy.banner.dismiss_a11y} variant="warning" />
        </View>
      </Section>
    </View>
  );
}
