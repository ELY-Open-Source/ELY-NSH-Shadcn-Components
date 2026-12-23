import { signal, View } from "nsh";
import { TabBar } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const ITEMS = copy.tabbar.items.split(" | ");
const GLYPHS = ["menu", "copy", "eye", "edit", "alert"] as const;

/** 0165 TabBar: the accent block slides under the chosen tab; the alerts tab carries its count. */
export function Demo() {
  const at = signal(0);
  const bar = (variant?: "floating") => (
    <TabBar label={copy.tabbar.label} items={ITEMS} glyphs={[...GLYPHS]} badges={[0, 0, 0, 0, 3]} badge={copy.tabbar.badge_a11y} current={at()} variant={variant} onChange={({ index }) => at.set(index)} />
  );
  return (
    <View class="gap-6 w-full max-w-96">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {bar()}
          {bar("floating")}
        </View>
      </Section>
    </View>
  );
}
