import { View } from "nsh";
import { SignupForm } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

const LABELS = [copy.signup.name_label, copy.signup.email_label, copy.signup.password_label, copy.signup.confirm_label, copy.signup.terms, copy.signup.show_a11y];
const STRENGTH = copy.signup.strength.split(" | ");
const ERRORS = [copy.signup.mismatch, copy.signup.email_error];

/** 0129 SignupForm: the button wakes once every field is right. */
export function Demo() {
  const form = (variant?: "plain") => (
    <SignupForm title={copy.signup.title} description={copy.signup.body} labels={LABELS} strength={STRENGTH} strengthLabel={copy.signup.strength_a11y} errors={ERRORS} submit={copy.signup.submit} variant={variant} />
  );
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
