import { View } from "nsh";
import { AddressForm } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

const LABELS = [copy.address.street, copy.address.city, copy.address.region, copy.address.postal, copy.address.country];
const COUNTRIES = copy.address.countries.split(" | ");

/** 0127 AddressForm: paired fields on wide screens, one column on narrow ones; a bad postal code shakes. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <AddressForm title={copy.address.title} labels={LABELS} countries={COUNTRIES} error={copy.address.postal_error} />
          <AddressForm title={copy.address.title} labels={LABELS} countries={COUNTRIES} error={copy.address.postal_error} variant="column" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <AddressForm title={copy.address.title} labels={LABELS} countries={COUNTRIES} error={copy.address.postal_error} value={["", "", "", "#", COUNTRIES[1]]} />
      </Section>
    </View>
  );
}
