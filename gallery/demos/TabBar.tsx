import { signal, Text, View } from "nsh";
import { TabBar } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const ITEMS = copy.tabbar.items.split(" | ");
const GLYPHS = ["home", "branch", "globe", "users", "bell"] as const;

/** 0165 TabBar: at the bottom of a phone's screen, with the count of open alerts. */
export function Demo() {
  const at = signal(0);
  const phone = (variant?: "floating") => (
    <View class="h-72 w-full max-w-sm overflow-hidden rounded-2xl border border-border bg-background">
      <View class="flex-1 gap-4 p-6 pb-4">
        <Text class="text-xl font-semibold tracking-tight text-foreground">{ITEMS[at()]}</Text>
        <View class="flex-1 rounded-lg bg-muted" />
      </View>
      <TabBar
        label={copy.tabbar.label}
        items={ITEMS}
        glyphs={[...GLYPHS]}
        badges={[0, 0, 0, 0, 3]}
        badge={copy.tabbar.badge_a11y}
        current={at()}
        variant={variant}
        onChange={({ index }) => at.set(index)}
      />
    </View>
  );
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>{phone()}</Section>
      <Section title={copy.looks.floating}>{phone("floating")}</Section>
    </View>
  );
}
