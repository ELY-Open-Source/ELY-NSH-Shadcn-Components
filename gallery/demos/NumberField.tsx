import { View } from "nsh";
import { NumberField } from "ely/shadcn";
import { copy } from "../copy/numeric";
import { Section } from "../section";

const BUILDS = { min: 1, max: 12, step: 1 };
const SEATS = { min: 1, max: 50, step: 1 };

/** 0049 NumberField, with 0050 Stepper, 0055 CurrencyInput, 0056 PercentInput and 0057 UnitInput as its variants. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-6">
          <View class="w-full max-w-xs">
            <NumberField label={copy.number.label} hint={copy.number.hint} value={3} range={BUILDS} />
          </View>
          <View class="w-full max-w-xs">
            <NumberField label={copy.currency.label} hint={copy.currency.hint} value={250} range={{ min: 0, max: 10000, step: 10 }} units={["$"]} variant="currency" />
          </View>
          <View class="w-full max-w-xs">
            <NumberField label={copy.percent.label} hint={copy.percent.hint} value={25} units={["%"]} variant="percent" />
          </View>
          <View class="w-full max-w-xs">
            <NumberField label={copy.unit.label} value={30} range={{ min: 1, max: 900, step: 1 }} units={["s", "min", "ms"]} variant="unit" />
          </View>
          <View class="w-full max-w-xs">
            <NumberField label={copy.stepper.label} value={8} range={SEATS} variant="stepper" />
          </View>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-end gap-6">
          <View class="w-40">
            <NumberField label={copy.size.small} value={3} range={BUILDS} size="small" />
          </View>
          <View class="w-40">
            <NumberField label={copy.size.default} value={3} range={BUILDS} />
          </View>
          <View class="w-40">
            <NumberField label={copy.size.large} value={3} range={BUILDS} size="large" />
          </View>
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="flex-row flex-wrap gap-6">
          <View class="w-40">
            <NumberField label={copy.number.label} value={3} range={BUILDS} disabled />
          </View>
          <View class="w-40">
            <NumberField label={copy.stepper.label} value={8} range={SEATS} variant="stepper" disabled />
          </View>
        </View>
      </Section>
    </View>
  );
}
