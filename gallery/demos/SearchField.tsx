import { signal, Text, View } from "nsh";
import { SearchField } from "ely/shadcn";
import { copy, fill } from "../copy/inputs";
import { Section } from "../section";

const ITEMS = copy.search.items.split(" | ");

/** 0016 SearchField: filters a command list as you type; the clear key and Escape empty it. */
export function Demo() {
  const query = signal("");
  const found = () => ITEMS.filter((item) => item.toLowerCase().includes(query().trim().toLowerCase()));
  return (
    <View class="gap-6 w-80">
      <Section title={copy.sections.variants}>
        <View class="gap-3">
          <SearchField label={copy.search.label} placeholder={copy.search.placeholder} clear={copy.search.clear} onChange={({ value }) => query.set(value)} />
          <View class="gap-1">
            {found().length === 0 ? (
              <Text class="font-mono text-xs text-muted-foreground">{copy.search.empty}</Text>
            ) : (
              found().map((item) => <Text class="font-mono text-xs text-foreground">{item}</Text>)
            )}
          </View>
          <Text class="font-mono text-xs text-muted-foreground">{fill(copy.search.count, { n: found().length })}</Text>
          <SearchField label={copy.search.label} placeholder={copy.search.placeholder} clear={copy.search.clear} variant="ghost" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-3">
          <SearchField label={copy.search.label} placeholder={copy.search.placeholder} clear={copy.search.clear} size="small" />
          <SearchField label={copy.search.label} placeholder={copy.search.placeholder} clear={copy.search.clear} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <SearchField label={copy.search.label} placeholder={copy.search.placeholder} clear={copy.search.clear} disabled />
      </Section>
    </View>
  );
}
