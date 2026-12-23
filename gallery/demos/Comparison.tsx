import { View } from "nsh";
import { Comparison } from "ely/shadcn";
import { copy } from "../copy/data";
import { Section } from "../section";

const PLANS = copy.compare.products.split(" | ");
const FEATURES = copy.compare.features.split(" | ");
const VALUES = copy.compare.values.split(" | ").map((row) => row.split(" / "));

/** 0158 Comparison: press a plan or use the arrow keys to choose one; the words in `marks` show as a check and a minus. */
export function Demo() {
  const plans = {
    label: copy.compare.label,
    products: PLANS,
    features: FEATURES,
    values: VALUES,
    marks: [copy.compare.included, copy.compare.excluded],
    recommended: copy.compare.recommended,
    pick: 1,
  };
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-10">
          <Comparison {...plans} />
          <Comparison {...plans} variant="columns" />
        </View>
      </Section>
    </View>
  );
}
