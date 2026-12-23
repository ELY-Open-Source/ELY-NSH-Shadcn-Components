import { signal, Text, View } from "nsh";
import { Button, CommandPalette, NavBar } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const ITEMS = copy.navbar.items.split(" | ");
const PROJECTS = ["acme-web", "acme-docs", "acme-api"];

/** A project's page: search finds its sections, back leads to the projects. */
function Page(props: { variant?: "line"; back?: string }) {
  const at = signal(0);
  const project = signal(0);
  const view = signal<"section" | "search" | "projects">("section");
  const go = (index: number) => {
    at.set(index);
    view.set("section");
  };
  const open = (index: number) => {
    project.set(index);
    go(0);
  };
  return (
    <View class="overflow-hidden rounded-xl border border-border">
      <NavBar
        label={copy.navbar.label}
        title={view() === "projects" ? "Acme" : PROJECTS[project()]}
        items={view() === "projects" ? [] : ITEMS}
        current={at()}
        menu={copy.navbar.menu_a11y}
        search={view() === "projects" ? "" : copy.navbar.search_a11y}
        back={view() === "projects" ? "" : props.back}
        variant={props.variant}
        onNavigate={({ index }) => go(index)}
        onSearch={() => view.set(view() === "search" ? "section" : "search")}
        onBack={() => view.set("projects")}
      />
      <View class="gap-4 p-6">
        {view() === "search" ? (
          <CommandPalette label={copy.navbar.search_a11y} placeholder={copy.palette.placeholder} groups={[copy.navbar.label]} commands={[ITEMS]} empty={copy.palette.empty} variant="inline" onRun={({ command }) => go(command)} />
        ) : view() === "projects" ? (
          <View class="items-start gap-2">
            {PROJECTS.map((name, index) => (
              <Button label={name} variant="outline" onPress={() => open(index)} />
            ))}
          </View>
        ) : (
          <View class="gap-4">
            <Text class="text-xl font-semibold tracking-tight text-foreground">{ITEMS[at()]}</Text>
            <View class="h-28 flex-row gap-4">
              <View class="flex-2 rounded-lg bg-muted" />
              <View class="flex-1 rounded-lg bg-muted" />
            </View>
          </View>
        )}
      </View>
    </View>
  );
}

/** 0163 NavBar: shaded or underlined at the current section; where the sections do not fit they fold into a menu. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <Page />
      </Section>
      <Section title={copy.looks.line}>
        <Page variant="line" back={copy.navbar.back_a11y} />
      </Section>
      <Section title={copy.looks.narrow}>
        <View class="w-full max-w-xs">
          <Page />
        </View>
      </Section>
    </View>
  );
}
