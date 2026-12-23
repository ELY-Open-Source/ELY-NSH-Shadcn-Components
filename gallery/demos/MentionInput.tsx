import { View } from "nsh";
import { MentionInput } from "ely/shadcn";
import { copy } from "../copy/editors";
import { Section } from "../section";

const { label, draft, placeholder, empty, hint } = copy.mention;
const PEOPLE = ["Mira Tanaka", "Jonas Lind", "Devon Chen", "Ravi Patel", "Claire Vogel", "Sora Kato"];
const ROLES = copy.mention.roles.split(" | ");

/** 0258 MentionInput: @ lists the teammates, letters narrow them, and those named stand under the field. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <View class="h-72 w-full max-w-md">
          <MentionInput label={label} value={draft} placeholder={placeholder} people={PEOPLE} roles={ROLES} labels={[empty, hint]} />
        </View>
      </Section>
      <Section title={copy.looks.composer}>
        <View class="w-full max-w-md">
          <MentionInput label={label} placeholder={placeholder} people={PEOPLE} roles={ROLES} labels={[empty, hint]} variant="composer" />
        </View>
      </Section>
    </View>
  );
}
