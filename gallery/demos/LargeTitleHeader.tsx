import { signal, Text, View } from "nsh";
import { LargeTitleHeader } from "ely/shadcn";
import { copy } from "../copy/mobile";
import { Section } from "../section";

const l = copy.largetitle;
const ROWS = l.rows.split(" | ");

/** 0295 LargeTitleHeader: the large title slides up and fades as the content scrolls, handing over to the small title in the bar. */
export function Demo() {
  const query = signal("");
  const rows = () => ROWS.filter((r) => r.toLowerCase().includes(query().toLowerCase()));
  const body = () => rows().map((r) => <Text class="font-mono text-xs text-foreground px-4 py-3 border-b border-border">{r}</Text>);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <View class="h-96">
            <LargeTitleHeader title={l.title} subtitle={l.subtitle} placeholder={l.search} labels={l.actions_a11y.split(" | ")} onSearch={({ query: q }) => query.set(q)}>
              {body()}
            </LargeTitleHeader>
          </View>
          <View class="h-96">
            <LargeTitleHeader title={l.title} subtitle={l.subtitle} placeholder={l.search} labels={l.actions_a11y.split(" | ")} onSearch={({ query: q }) => query.set(q)} variant="ink">
              {body()}
            </LargeTitleHeader>
          </View>
        </View>
      </Section>
    </View>
  );
}
