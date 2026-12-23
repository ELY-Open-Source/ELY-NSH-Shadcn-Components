import { View } from "nsh";
import { EmptyState } from "ely/shadcn";
import { copy } from "../copy/feedback";
import { Section } from "../section";

/** 0083 EmptyState: a page without deployments, and a panel without domains. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <View class="rounded-xl border border-border">
            <EmptyState glyph="branch" title={copy.empty.title} body={copy.empty.body} action={copy.empty.action} />
          </View>
          <View class="w-full max-w-md rounded-xl border border-border">
            <EmptyState glyph="globe" title={copy.empty.domains_title} body={copy.empty.domains_body} action={copy.empty.domains_action} variant="inline" />
          </View>
        </View>
      </Section>
    </View>
  );
}
