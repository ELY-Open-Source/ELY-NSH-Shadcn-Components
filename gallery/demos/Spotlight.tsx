import { View } from "nsh";
import { Spotlight } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const CATEGORIES = copy.spotlight.categories.split(" | ");
const RESULTS = [["acme-web", "acme-docs", "acme-api"], ["acme.com", "docs.acme.com"], copy.spotlight.guides.split(" | ")];
const DETAILS = [copy.spotlight.projects_details, copy.spotlight.domains_details, copy.spotlight.guides_details].map((details) => details.split(" | "));

/** 0178 Spotlight: the highlighted result beside the list, or a list with the details in it. */
export function Demo() {
  const search = (variant?: "list") => (
    <Spotlight
      label={copy.spotlight.label}
      placeholder={copy.spotlight.placeholder}
      categories={CATEGORIES}
      results={RESULTS}
      details={DETAILS}
      hint={copy.spotlight.hint}
      empty={copy.spotlight.empty}
      variant={variant}
    />
  );
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>{search()}</Section>
      <Section title={copy.looks.list}>
        <View class="w-full max-w-md">{search("list")}</View>
      </Section>
    </View>
  );
}
