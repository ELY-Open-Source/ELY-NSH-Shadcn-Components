import { View } from "nsh";
import { AddressForm } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

const LABELS = [copy.address.street, copy.address.city, copy.address.region, copy.address.postal, copy.address.country];
const COUNTRIES = copy.address.countries.split(" | ");

/** 0127 AddressForm: pairs where there is room, one column on phones. */
export function Demo() {
  const form = (value: string[], variant?: "column") => (
    <AddressForm title={copy.address.title} labels={LABELS} countries={COUNTRIES} error={copy.address.postal_error} value={value} variant={variant} />
  );
  return (
    <View class="w-full max-w-xl gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-10">
          {form(["Torstrasse 140", "Berlin", "Berlin", "10119", COUNTRIES[1]])}
          {form([], "column")}
        </View>
      </Section>
      <Section title={copy.sections.states}>{form(["Torstrasse 140", "Berlin", "Berlin", "1#", COUNTRIES[1]])}</Section>
    </View>
  );
}
