import { signal, Text, View } from "nsh";
import { LargeTitleHeader } from "ely/shadcn";
import { copy } from "../copy/mobile";
import { Section } from "../section";

const PROJECTS = ["acme-web", "analytics", "billing", "checkout", "console", "docs", "edge-proxy", "landing", "mobile-api", "status-page"];
const LABELS = copy.largetitle.actions_a11y.split(" | ");

/** 0295 LargeTitleHeader: scroll the list to hand the title over to the bar. */
export function Demo() {
  const phone = (variant?: "leading") => {
    const query = signal("");
    const found = () => PROJECTS.filter((name) => name.includes(query().trim().toLowerCase()));
    return (
      <View class="h-120 w-full max-w-sm overflow-hidden rounded-xl border border-border">
        <LargeTitleHeader title={copy.largetitle.title} subtitle={copy.largetitle.subtitle} placeholder={copy.largetitle.search} labels={LABELS} variant={variant} onSearch={({ query: text }) => query.set(text)}>
          {found().map((name) => (
            <View class="gap-0.5 border-t border-border px-4 py-3">
              <Text class="text-sm font-medium text-foreground">{name}</Text>
              <Text class="text-sm text-muted-foreground">{`${name}.acme.dev`}</Text>
            </View>
          ))}
        </LargeTitleHeader>
      </View>
    );
  };
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {phone()}
          {phone("leading")}
        </View>
      </Section>
    </View>
  );
}
