import { View } from "nsh";
import { Coachmark } from "ely/shadcn";
import { copy } from "../copy/overlays";
import { Section } from "../section";

/** 0194 Coachmark: two controls of an app explained where they stand. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-x-6 gap-y-44 pb-44">
          <View class="w-72">
            <Coachmark target={copy.coachmark.target} title={copy.coachmark.title} body={copy.coachmark.body} dismiss={copy.coachmark.dismiss} />
          </View>
          <Coachmark target={copy.coachmark.invite_target} title={copy.coachmark.invite_title} body={copy.coachmark.invite_body} dismiss={copy.coachmark.dismiss} variant="primary" />
        </View>
      </Section>
    </View>
  );
}
