import { View } from "nsh";
import { TabbedDocument } from "ely/shadcn";
import { copy } from "../copy/desktop";
import { Section } from "../section";

const FILES = ["config.json", "schema.sql", "checkout.ts", "README.md"];
const BODIES = copy.documents.bodies.split(" | ");
const LABELS = [copy.documents.close_a11y, copy.documents.new_a11y, copy.documents.edited_a11y, copy.documents.empty];

/** 0288 TabbedDocument: a dot marks a file not saved; the plus opens the file closed last. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <TabbedDocument label={copy.documents.label} names={FILES} bodies={BODIES} edited={[0, 2]} labels={LABELS} />
          <TabbedDocument label={copy.documents.label} names={FILES} bodies={BODIES} edited={[2]} labels={LABELS} variant="line" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <TabbedDocument label={copy.documents.label} names={[]} labels={["", "", "", copy.documents.empty]} />
      </Section>
    </View>
  );
}
