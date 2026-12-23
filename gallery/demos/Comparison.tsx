import { View } from "nsh";
import { Comparison } from "ely/shadcn";
import { copy } from "../copy/data";
import { Section } from "../section";

const PRODUCTS = copy.compare.products.split(" | ");
const FEATURES = copy.compare.features.split(" | ");
const VALUES = copy.compare.values.split(" | ").map((row) => row.split(" / "));

/** 0158 Comparison: the recommended product is ruled vermilion; a press fills the chosen column. */
export function Demo() {
  const table = (variant?: "columns") => (
    <Comparison label={copy.compare.label} products={PRODUCTS} features={FEATURES} values={VALUES} recommended={copy.compare.recommended} pick={1} variant={variant} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {table()}
          {table("columns")}
        </View>
      </Section>
    </View>
  );
}
