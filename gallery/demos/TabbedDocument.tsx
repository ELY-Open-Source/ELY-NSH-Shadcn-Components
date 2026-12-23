import { View } from "nsh";
import { TabbedDocument } from "ely/shadcn";
import { copy } from "../copy/desktop";
import { Section } from "../section";

const t = copy.documents;
const LABELS = [t.close_a11y, t.new_a11y, t.edited_a11y, t.empty];

/** 0288 TabbedDocument: the shown tab's rule draws out from its middle; an unsaved dot turns into the close key; the plus key reopens the last closed file. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <TabbedDocument label={t.label} names={t.names.split(" | ")} bodies={t.bodies.split(" | ")} edited={[0, 2]} labels={LABELS} />
          <TabbedDocument label={t.label} names={t.names.split(" | ")} bodies={t.bodies.split(" | ")} edited={[1]} labels={LABELS} variant="strip" />
        </View>
      </Section>
    </View>
  );
}
