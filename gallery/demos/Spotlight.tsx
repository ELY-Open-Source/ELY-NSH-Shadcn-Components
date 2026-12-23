import { View } from "nsh";
import { Spotlight } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const CATEGORIES = copy.spotlight.categories.split(" | ");
const ROWS = copy.spotlight.results.split(" | ").map((row) => row.split(" / "));
const grouped = (part: number) => CATEGORIES.map((_, c) => ROWS.filter((row) => Number(row[0]) === c).map((row) => row[part]));

/** 0178 Spotlight: the highlight band slides between results; the preview rises in with each one. */
export function Demo() {
  const search = (variant?: "list") => (
    <Spotlight label={copy.spotlight.label} placeholder={copy.spotlight.placeholder} categories={CATEGORIES} results={grouped(1)} details={grouped(2)} hint={copy.spotlight.hint} empty={copy.spotlight.empty} variant={variant} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {search()}
          <View class="w-full max-w-96">{search("list")}</View>
        </View>
      </Section>
    </View>
  );
}
