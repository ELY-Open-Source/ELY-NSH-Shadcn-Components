import { View } from "nsh";
import { PaymentCardForm } from "ely/shadcn";
import { copy, fill } from "../copy/forms";
import { Section } from "../section";

const LABELS = [copy.paycard.number_label, copy.paycard.expiry_label, copy.paycard.cvc_label, copy.paycard.holder_label];
const ERRORS = [copy.paycard.number_error, copy.paycard.expiry_error, copy.paycard.cvc_error, copy.paycard.holder_error];
const PAY = fill(copy.paycard.submit, { total: "$20.00" });

/** 0130 PaymentCardForm: type 4242 to see the network; paying marks what is missing. */
export function Demo() {
  const form = (variant?: "plain") => <PaymentCardForm title={copy.paycard.title} labels={LABELS} errors={ERRORS} network={copy.paycard.brand_a11y} submit={PAY} variant={variant} />;
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-10">
          {form()}
          {form("plain")}
        </View>
      </Section>
    </View>
  );
}
