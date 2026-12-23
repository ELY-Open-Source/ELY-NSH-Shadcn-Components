import { View } from "nsh";
import { SearchBar } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

const SCOPES = copy.searchbar.scopes.split(" | ");
const RECENT = copy.searchbar.recent.split(" | ");

/** 0131 SearchBar: the searches before show while the field is empty. */
export function Demo() {
  const bar = (variant?: "card") => (
    <SearchBar
      placeholder={copy.searchbar.placeholder}
      scopes={SCOPES}
      scopeLabel={copy.searchbar.scope_a11y}
      submit={copy.searchbar.submit}
      recentHeading={copy.searchbar.recent_heading}
      recent={RECENT}
      clear={copy.searchbar.clear_a11y}
      variant={variant}
    />
  );
  return (
    <View class="w-full max-w-2xl gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-10">
          {bar()}
          {bar("card")}
        </View>
      </Section>
    </View>
  );
}
