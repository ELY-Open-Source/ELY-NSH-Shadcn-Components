import { signal, View } from "nsh";
import { LoginForm } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

const LABELS = [copy.login.user_label, copy.login.password_label, copy.login.remember, copy.login.forgot, copy.login.show_a11y];

/** 0128 LoginForm: log in to see it busy, then refused. */
export function Demo() {
  const busy = signal(false);
  const error = signal("");
  const submit = () => {
    error.set("");
    busy.set(true);
    setTimeout(() => {
      busy.set(false);
      error.set(copy.login.error);
    }, 1200);
  };
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-10">
          <View accessibilityState={{ busy: busy() }}>
            <LoginForm title={copy.login.title} description={copy.login.body} labels={LABELS} submit={copy.login.submit} loading={busy()} error={error()} onSubmit={submit} />
          </View>
          <LoginForm title={copy.login.title} description={copy.login.body} labels={LABELS} submit={copy.login.submit} variant="plain" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="gap-6">
          <LoginForm title={copy.login.title} description={copy.login.body} labels={LABELS} submit={copy.login.submit} error={copy.login.error} />
          <LoginForm title={copy.login.title} description={copy.login.body} labels={LABELS} submit={copy.login.submit} loading />
        </View>
      </Section>
    </View>
  );
}
