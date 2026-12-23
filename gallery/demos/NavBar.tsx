import { signal, Text, View } from "nsh";
import { NavBar } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const ITEMS = copy.navbar.items.split(" | ");

/** 0163 NavBar: shaded or underlined at the current section; where the sections do not fit they fold into a menu. */
export function Demo() {
  const at = signal(0);
  const page = (variant?: "line", back?: string) => (
    <View class="overflow-hidden rounded-xl border border-border">
      <NavBar
        label={copy.navbar.label}
        title="Acme"
        items={ITEMS}
        current={at()}
        menu={copy.navbar.menu_a11y}
        search={copy.navbar.search_a11y}
        back={back}
        variant={variant}
        onNavigate={({ index }) => at.set(index)}
      />
      <View class="gap-4 p-6">
        <Text class="text-xl font-semibold tracking-tight text-foreground">{ITEMS[at()]}</Text>
        <View class="h-28 flex-row gap-4">
          <View class="flex-2 rounded-lg bg-muted" />
          <View class="flex-1 rounded-lg bg-muted" />
        </View>
      </View>
    </View>
  );
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>{page()}</Section>
      <Section title={copy.looks.line}>{page("line", copy.navbar.back_a11y)}</Section>
      <Section title={copy.looks.narrow}>
        <View class="w-full max-w-xs">{page()}</View>
      </Section>
    </View>
  );
}
