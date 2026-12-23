import { signal, Text, View } from "nsh";
import { SignupForm } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

const LABELS = [copy.signup.name_label, copy.signup.email_label, copy.signup.password_label, copy.signup.confirm_label, copy.signup.terms];
const STRENGTH = copy.signup.strength.split(" | ");
const ERRORS = [copy.signup.mismatch, copy.signup.email_error];

/** 0129 SignupForm: the meter's segments fill as the password grows strong; the key wakes once all is valid. */
export function Demo() {
  const made = signal("");
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <SignupForm title={copy.signup.title} labels={LABELS} strength={STRENGTH} strengthLabel={copy.signup.strength_a11y} errors={ERRORS} submit={copy.signup.submit} onSubmit={({ name }) => made.set(name)} />
          <SignupForm title={copy.signup.title} labels={LABELS} strength={STRENGTH} strengthLabel={copy.signup.strength_a11y} errors={ERRORS} submit={copy.signup.submit} variant="bare" />
        </View>
      </Section>
      {made() ? <Text class="font-mono text-xs text-foreground">{made()}</Text> : null}
    </View>
  );
}
