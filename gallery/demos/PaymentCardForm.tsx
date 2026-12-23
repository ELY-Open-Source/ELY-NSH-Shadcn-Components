import { View } from "nsh";
import { PaymentCardForm } from "ely/shadcn";
import { copy, fill } from "../copy/forms";
import { Section } from "../section";

const LABELS = [copy.paycard.number_label, copy.paycard.expiry_label, copy.paycard.cvc_label, copy.paycard.holder_label];
const ERRORS = [copy.paycard.number_error, copy.paycard.expiry_error, copy.paycard.cvc_error];
const TOTAL = "$249.00";

/** 0130 PaymentCardForm: the drawn card follows the typing and turns to its back for the security code. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <PaymentCardForm title={copy.paycard.title} labels={LABELS} errors={ERRORS} submit={fill(copy.paycard.submit, { total: TOTAL })} />
          <PaymentCardForm title={copy.paycard.title} labels={LABELS} errors={ERRORS} submit={fill(copy.paycard.submit, { total: TOTAL })} variant="fields" />
        </View>
      </Section>
    </View>
  );
}
