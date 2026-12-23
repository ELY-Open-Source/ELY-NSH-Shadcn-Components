import { signal, View } from "nsh";
import { Highlight, SearchField } from "ely/shadcn";
import { copy } from "../copy/typography";
import { Section } from "../section";

const PAGES = copy.highlight.items.split(" | ");

/** 0069 Highlight: what was searched for stands out in each result, on a tint or underlined. */
export function Demo() {
  const query = signal(copy.highlight.query);
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-sm gap-6">
          <SearchField
            label={copy.highlight.label}
            placeholder={copy.highlight.placeholder}
            clear={copy.highlight.clear}
            value={query()}
            onChange={({ value }) => query.set(value)}
          />
          <View class="gap-3">
            {PAGES.map((page) => (
              <Highlight text={page} query={query()} />
            ))}
          </View>
          <View class="gap-3">
            {PAGES.map((page) => (
              <Highlight text={page} query={query()} variant="underline" />
            ))}
          </View>
        </View>
      </Section>
    </View>
  );
}
