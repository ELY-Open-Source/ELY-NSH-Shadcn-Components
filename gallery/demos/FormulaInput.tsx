import { View } from "nsh";
import { FormulaInput } from "ely/shadcn";
import { copy } from "../copy/editors";
import { Section } from "../section";

const { label, placeholder, error, result } = copy.formula;
const FUNCTIONS = ["SUM", "AVG", "MIN", "MAX", "RMS", "DB"];
const DESCRIPTIONS = copy.formula.descriptions.split(" | ");

/** 0262 FormulaInput: the tokens take their colors under the field, the result follows, and a wrong formula says so. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <View class="w-full max-w-md">
          <FormulaInput label={label} value="SUM(12, 8.5) * 30 - MIN(40, 65)" placeholder={placeholder} functions={FUNCTIONS} descriptions={DESCRIPTIONS} labels={[error, result]} />
        </View>
      </Section>
      <Section title={copy.looks.inline}>
        <View class="w-full max-w-md">
          <FormulaInput label={label} value="AVG(420, 380) / 4" placeholder={placeholder} functions={FUNCTIONS} descriptions={DESCRIPTIONS} labels={[error, result]} variant="inline" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="w-full max-w-md gap-6">
          <FormulaInput label={label} placeholder={placeholder} functions={FUNCTIONS} descriptions={DESCRIPTIONS} labels={[error, result]} />
          <FormulaInput label={label} value="SUM(12, 8.5" placeholder={placeholder} functions={FUNCTIONS} descriptions={DESCRIPTIONS} labels={[error, result]} />
        </View>
      </Section>
    </View>
  );
}
