import { signal, View } from "nsh";
import { NavigationRail } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const ITEMS = copy.rail.items.split(" | ");
const GLYPHS = ["menu", "copy", "eye", "edit", "alert"] as const;

/** 0173 NavigationRail: the record dot breathes on the action plate; the menu key widens the rail. */
export function Demo() {
  const at = signal(0);
  const rail = (variant?: "expanded") => (
    <View class="h-96">
      <NavigationRail label={copy.rail.label} items={ITEMS} glyphs={[...GLYPHS]} current={at()} action={copy.rail.action} menu={copy.rail.menu_a11y} variant={variant} onChange={({ index }) => at.set(index)} />
    </View>
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-6">
          {rail()}
          {rail("expanded")}
        </View>
      </Section>
    </View>
  );
}
