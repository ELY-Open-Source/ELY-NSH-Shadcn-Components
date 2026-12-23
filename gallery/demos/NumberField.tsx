import { signal, Text, View } from "nsh";
import { NumberField } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy, fill } from "../copy/numeric";
import { Section } from "../section";

const UNITS = copy.unit.units.split(" | ");

/** 0049 NumberField: a chevron column steps the number; Stepper (0050), CurrencyInput (0055), PercentInput (0056) and UnitInput (0057) are its variants. */
export function Demo() {
  const channels = signal(4);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6 w-80">
          <NumberField label={copy.number.label} hint={copy.number.hint} value={120} range={{ min: 20, max: 300, step: 1 }} />
          <View class="gap-2">
            <NumberField label={copy.stepper.label} value={4} range={{ min: 1, max: 16, step: 1 }} variant="stepper" onChange={({ value }) => channels.set(value)} />
            <Text class="font-mono text-xs text-foreground">{fill(copy.stepper.value, { value: channels() })}</Text>
          </View>
          <NumberField label={copy.currency.label} hint={copy.currency.hint} value={1240} range={{ min: 0, max: 100000, step: 0.01 }} units={[copy.currency.symbol]} variant="currency" />
          <NumberField label={copy.percent.label} hint={copy.percent.hint} value={35} units={[copy.percent.symbol]} variant="percent" />
          <NumberField label={copy.unit.label} value={250} range={{ min: 0, max: 10000, step: 1 }} units={UNITS} variant="unit" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <NumberField label={copy.number.label} value={120} range={{ min: 20, max: 300, step: 1 }} size="small" />
          <NumberField label={copy.number.label} value={120} range={{ min: 20, max: 300, step: 1 }} size="large" />
        </HStack>
      </Section>
      <Section title={copy.sections.states}>
        <HStack>
          <NumberField label={copy.number.label} value={120} range={{ min: 20, max: 300, step: 1 }} disabled />
          <NumberField label={copy.stepper.label} value={4} range={{ min: 1, max: 16, step: 1 }} variant="stepper" disabled />
        </HStack>
      </Section>
    </View>
  );
}
