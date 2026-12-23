import { signal, Text, View } from "nsh";
import { NavigationRail } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const ITEMS = copy.rail.items.split(" | ");
const GLYPHS = ["grid", "clock", "globe", "users", "activity"] as const;

/** 0173 NavigationRail: beside a page, narrow or wide; its top button switches between the two. */
export function Demo() {
  const at = signal(0);
  const page = (variant?: "expanded") => (
    <View class="h-[420px] flex-row overflow-hidden rounded-xl border border-border">
      <NavigationRail
        label={copy.rail.label}
        items={ITEMS}
        glyphs={[...GLYPHS]}
        current={at()}
        action={copy.rail.action}
        menu={copy.rail.menu_a11y}
        variant={variant}
        onChange={({ index }) => at.set(index)}
      />
      <View class="min-w-0 flex-1 gap-4 p-6 max-sm:hidden">
        <Text class="text-xl font-semibold tracking-tight text-foreground">{ITEMS[at()]}</Text>
        <View class="flex-1 rounded-lg bg-muted" />
      </View>
    </View>
  );
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>{page()}</Section>
      <Section title={copy.looks.expanded}>{page("expanded")}</Section>
    </View>
  );
}
