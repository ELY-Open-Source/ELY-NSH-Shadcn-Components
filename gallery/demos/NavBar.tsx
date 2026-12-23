import { signal, View } from "nsh";
import { NavBar } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const ITEMS = copy.navbar.items.split(" | ");

/** 0163 NavBar: the vermilion bar slides and stretches to the chosen section; narrow, the sections fold into the menu key. */
export function Demo() {
  const at = signal(0);
  const bar = (variant?: "ink") => (
    <NavBar label={copy.navbar.label} title={copy.navbar.title} items={ITEMS} current={at()} menu={copy.navbar.menu_a11y} search={copy.navbar.search_a11y} back={copy.navbar.back_a11y} variant={variant} onNavigate={({ index }) => at.set(index)} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          {bar()}
          {bar("ink")}
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="w-80">{bar()}</View>
      </Section>
    </View>
  );
}
