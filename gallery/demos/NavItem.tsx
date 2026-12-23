import { signal, View } from "nsh";
import { NavItem } from "ely/shadcn";
import { copy } from "../copy/links";
import { Section } from "../section";

const NAMES = copy.nav.items.split(" | ");
const GLYPHS = ["menu", "copy", "eye", "edit", "alert"] as const;

/** 0114 NavItem: the current destination lights its rail; the bar look runs it along the top edge. */
export function Demo() {
  const at = signal(0);
  const items = (variant?: "bar") =>
    NAMES.map((name, i) => (
      <NavItem label={name} glyph={GLYPHS[i]} count={i === 4 ? 3 : 0} countLabel={copy.nav.badge} current={at() === i} variant={variant} onPress={() => at.set(i)} />
    ));
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <View class="w-64 border border-border" role="navigation" accessibilityLabel={copy.nav.label}>
            {items()}
          </View>
          <View class="flex-row border-t border-border" role="navigation" accessibilityLabel={copy.nav.label}>
            {items("bar")}
          </View>
        </View>
      </Section>
    </View>
  );
}
