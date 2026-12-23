import { View } from "nsh";
import { Coachmark } from "ely/shadcn";
import { copy } from "../copy/overlays";
import { Section } from "../section";

/** 0194 Coachmark: a vermilion ring widens from the beacon until the bubble is acknowledged. */
export function Demo() {
  const mark = (variant?: "ink") => <Coachmark target={copy.coachmark.target} title={copy.coachmark.title} body={copy.coachmark.body} dismiss={copy.coachmark.dismiss} variant={variant} />;
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-6 pb-48">
          {mark()}
          {mark("ink")}
        </View>
      </Section>
    </View>
  );
}
