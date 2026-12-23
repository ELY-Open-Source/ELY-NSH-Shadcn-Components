import { signal, Text, View } from "nsh";
import { SideBar } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const SECTIONS = copy.sidebar.sections.split(" | ");
const ITEMS = copy.sidebar.items.split(" | ");
const MEMBERS = [0, 0, 0, 0, 1, 1, 1];
const GLYPHS = ["home", "branch", "globe", "terminal", "users", "activity", "creditCard"] as const;

/** 0164 SideBar: beside a page it navigates; its button folds it to the icons. */
export function Demo() {
  const at = signal(0);
  const page = () => (
    <View class="min-w-0 flex-1 gap-4 p-6 max-sm:hidden">
      <Text class="text-xl font-semibold tracking-tight text-foreground">{ITEMS[at()]}</Text>
      <View class="flex-1 rounded-lg bg-muted" />
    </View>
  );
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <View class="h-[312px] flex-row overflow-hidden rounded-xl border border-border">
          <SideBar label={copy.sidebar.label} sections={SECTIONS} items={ITEMS} members={MEMBERS} glyphs={[...GLYPHS]} current={at()} onNavigate={({ index }) => at.set(index)} />
          {page()}
        </View>
      </Section>
      <Section title={copy.looks.floating}>
        <View class="h-[424px] flex-row overflow-hidden rounded-xl border border-border p-2">
          <SideBar
            label={copy.sidebar.label}
            sections={SECTIONS}
            items={ITEMS}
            members={MEMBERS}
            glyphs={[...GLYPHS]}
            current={at()}
            footer={copy.sidebar.footer}
            variant="floating"
            onNavigate={({ index }) => at.set(index)}
          />
          {page()}
        </View>
      </Section>
    </View>
  );
}
