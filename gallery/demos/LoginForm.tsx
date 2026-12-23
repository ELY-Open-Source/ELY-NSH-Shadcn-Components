import { signal, View } from "nsh";
import { LoginForm } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

const LABELS = [copy.login.user_label, copy.login.password_label, copy.login.remember, copy.login.forgot, copy.login.show_a11y];

/** 0128 LoginForm: the title LED lights while signing in; a failure drops a strip in and shakes the card. */
export function Demo() {
  const tries = signal(0);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <LoginForm title={copy.login.title} labels={LABELS} submit={copy.login.submit} error={tries() % 2 === 1 ? copy.login.error : ""} onSubmit={() => tries.set(tries() + 1)} />
          <LoginForm title={copy.login.title} labels={LABELS} submit={copy.login.submit} variant="bare" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <LoginForm title={copy.login.title} labels={LABELS} submit={copy.login.submit} loading />
      </Section>
    </View>
  );
}
