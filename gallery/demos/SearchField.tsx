import { signal, Text, View } from "nsh";
import { SearchField, type SearchFieldProps } from "ely/shadcn";
import { copy } from "../copy/inputs";
import { Section } from "../section";

const PROJECTS = ["acme-web", "acme-docs", "acme-api", "checkout", "status-page"];

/** 0016 SearchField: a box of its own, or the first row of the list it filters. */
export function Demo() {
  const query = signal("");
  const found = () => PROJECTS.filter((name) => name.includes(query().trim().toLowerCase()));
  const search = (props?: Partial<SearchFieldProps>) => <SearchField label={copy.search.label} placeholder={copy.search.placeholder} clear={copy.search.clear} {...props} />;
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap items-start gap-6">
          <View class="w-full max-w-xs">{search()}</View>
          <View class="w-full max-w-xs rounded-lg border border-border">
            {search({ variant: "ghost", onChange: ({ value }) => query.set(value) })}
            <View class="min-h-48 p-1">
              {found().map((name) => (
                <Text class="px-2 py-1.5 text-sm text-foreground">{name}</Text>
              ))}
              {found().length === 0 && <Text class="px-2 py-1.5 text-sm text-muted-foreground">{copy.search.empty}</Text>}
            </View>
          </View>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-center gap-6">
          <View class="w-48">{search({ size: "small" })}</View>
          <View class="w-48">{search()}</View>
          <View class="w-48">{search({ size: "large" })}</View>
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="flex-row flex-wrap items-center gap-6">
          <View class="w-full max-w-xs">{search({ value: "acme" })}</View>
          <View class="w-full max-w-xs">{search({ disabled: true })}</View>
        </View>
      </Section>
    </View>
  );
}
