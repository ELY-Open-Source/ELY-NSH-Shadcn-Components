import { View } from "nsh";
import { MentionInput } from "ely/shadcn";
import { copy } from "../copy/editors";
import { Section } from "../section";

const m = copy.mention;

/** 0258 MentionInput: an at sign unfolds the operators, the typed part lights in each name, and a chosen name drops in as a plate. */
export function Demo() {
  const field = (variant?: "composer") => (
    <MentionInput label={m.label} placeholder={m.placeholder} people={m.people.split(" | ")} roles={m.roles.split(" | ")} labels={[m.empty, m.hint]} variant={variant} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {field()}
          {field("composer")}
        </View>
      </Section>
    </View>
  );
}
