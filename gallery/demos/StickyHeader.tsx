import { View } from "nsh";
import { StickyHeader } from "ely/shadcn";
import { copy } from "../copy/mobile";
import { Section } from "../section";

const TEAM = {
  A: ["Ada Okafor", "Amir Haddad", "Ana Duarte", "Anton Weiss"],
  B: ["Bao Nguyen", "Ben Carter", "Bianca Rossi"],
  C: ["Chloe Martin", "Cyrus Patel"],
  D: ["Dan Kim", "Dina Farouk", "Diego Alvarez", "Dora Lind"],
  E: ["Elif Demir", "Emil Larsen", "Esther Mensah"],
};
const LETTERS = Object.keys(TEAM);
const MEMBERS = Object.values(TEAM);

/** 0299 StickyHeader: scroll, or jump to a letter with the index. */
export function Demo() {
  const phone = (variant?: "line") => (
    <View class="h-96 w-full max-w-sm overflow-hidden rounded-xl border border-border">
      <StickyHeader label={copy.sticky.label} sections={LETTERS} counts={MEMBERS.map((names) => names.length)} rows={MEMBERS.flat()} variant={variant} />
    </View>
  );
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {phone()}
          {phone("line")}
        </View>
      </Section>
    </View>
  );
}
