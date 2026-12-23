import { View } from "nsh";
import { FormulaInput } from "ely/shadcn";
import { copy } from "../copy/editors";
import { Section } from "../section";

const f = copy.formula;

/** 0262 FormulaInput: each token drops onto the tape, the result rolls up, and a broken formula shakes the line. */
export function Demo() {
  const field = (variant?: "inline") => (
    <FormulaInput label={f.label} value="RMS(0.5, 0.25) * 2" placeholder={f.placeholder} functions={f.functions.split(" | ")} descriptions={f.descriptions.split(" | ")} labels={[f.error, f.result]} variant={variant} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {field()}
          {field("inline")}
        </View>
      </Section>
    </View>
  );
}
