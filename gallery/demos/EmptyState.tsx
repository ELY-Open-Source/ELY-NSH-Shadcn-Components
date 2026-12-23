import { View } from "nsh";
import { EmptyState } from "ely/shadcn";
import { copy } from "../copy/feedback";
import { Section } from "../section";

/** 0083 EmptyState: the reticle sends out a sonar square over the registration plate. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <EmptyState title={copy.empty.title} body={copy.empty.body} action={copy.empty.action} />
          <EmptyState title={copy.empty.title} body={copy.empty.body} variant="inline" />
        </View>
      </Section>
    </View>
  );
}
