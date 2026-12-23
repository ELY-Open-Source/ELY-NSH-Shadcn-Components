import { signal, Text, View } from "nsh";
import { SearchBar } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

const SCOPES = copy.searchbar.scopes.split(" | ");
const RECENT = copy.searchbar.recent.split(" | ");

/** 0131 SearchBar: scope tabs slide their underline; recent searches fade out as typing starts. */
export function Demo() {
  const last = signal("");
  const bar = (variant?: "inset") => (
    <SearchBar placeholder={copy.searchbar.placeholder} scopes={SCOPES} scopeLabel={copy.searchbar.scope_a11y} submit={copy.searchbar.submit} recentHeading={copy.searchbar.recent_heading} recent={RECENT} clear={copy.searchbar.clear_a11y} variant={variant} onSearch={({ scope, query }) => last.set(`${SCOPES[scope]} / ${query}`)} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {bar()}
          {bar("inset")}
        </View>
      </Section>
      {last() ? <Text class="font-mono text-xs text-foreground">{last()}</Text> : null}
    </View>
  );
}
