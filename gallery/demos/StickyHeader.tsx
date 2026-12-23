import { View } from "nsh";
import { StickyHeader } from "ely/shadcn";
import { copy } from "../copy/mobile";
import { Section } from "../section";

const s = copy.sticky;

/** 0299 StickyHeader: section heads pin while their rows pass under and light their lamp; the numbered rail jumps between sections. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <StickyHeader label={s.label} sections={s.sections.split(" | ")} counts={[3, 3, 3, 3]} rows={s.rows.split(" | ")} />
          <StickyHeader label={s.label} sections={s.sections.split(" | ")} counts={[3, 3, 3, 3]} rows={s.rows.split(" | ")} variant="rule" />
        </View>
      </Section>
    </View>
  );
}
