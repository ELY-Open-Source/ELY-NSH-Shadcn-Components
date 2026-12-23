import { signal, View } from "nsh";
import { NavItem } from "ely/shadcn";
import { copy } from "../copy/links";
import { Section } from "../section";

const NAMES = copy.nav.items.split(" | ");
const GLYPHS = ["home", "activity", "globe", "users", "bell"] as const;
const COUNTS = [0, 0, 0, 0, 3];

/** 0114 NavItem: the rows of a sidebar, or the cells of a phone's bottom bar. */
export function Demo() {
  const at = signal(0);
  const items = (variant?: "bar") =>
    NAMES.map((name, i) => <NavItem label={name} glyph={GLYPHS[i]} count={COUNTS[i]} countLabel={copy.nav.badge} current={at() === i} variant={variant} onPress={() => at.set(i)} />);
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <View class="w-60 gap-1 rounded-xl border border-border p-2" role="navigation" accessibilityLabel={copy.nav.label}>
            {items()}
          </View>
          <View class="w-full max-w-sm flex-row rounded-xl border border-border px-1" role="navigation" accessibilityLabel={copy.nav.label}>
            {items("bar")}
          </View>
        </View>
      </Section>
    </View>
  );
}
