import { signal, View } from "nsh";
import { LoginForm } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

const LABELS = [copy.login.user_label, copy.login.password_label, copy.login.remember, copy.login.forgot, copy.login.show_a11y];

/** 0128 LoginForm: log in to see it busy, then refused. */
export function Demo() {
  const form = (state?: { variant?: "plain"; busy?: boolean; error?: string }) => {
    const busy = signal(state?.busy ?? false);
    const error = signal(state?.error ?? "");
    const body = signal<string>(copy.login.body);
    const submit = () => {
      error.set("");
      busy.set(true);
      setTimeout(() => {
        busy.set(false);
        error.set(copy.login.error);
      }, 1200);
    };
    return (
      <View accessibilityState={{ busy: busy() }}>
        <LoginForm title={copy.login.title} description={body()} labels={LABELS} submit={copy.login.submit} loading={busy()} error={error()} variant={state?.variant} onSubmit={submit} onForgot={() => body.set(copy.login.reset_sent)} />
      </View>
    );
  };
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-10">
          {form()}
          {form({ variant: "plain" })}
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="gap-6">
          {form({ error: copy.login.error })}
          {form({ busy: true })}
        </View>
      </Section>
    </View>
  );
}
