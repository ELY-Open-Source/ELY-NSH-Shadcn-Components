import { View } from "nsh";
import { Callout } from "ely/shadcn";
import { copy } from "../copy/overlays";
import { Section } from "../section";

/** 0196 Callout: an anchor square, a leader down and across, the note at its end. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-8">
          <Callout title={copy.callout.title} body={copy.callout.body} />
          <Callout title={copy.callout.warning_title} body={copy.callout.warning_body} variant="warning" />
        </View>
      </Section>
    </View>
  );
}
