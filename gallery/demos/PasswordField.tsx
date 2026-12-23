import { signal, View } from "nsh";
import { PasswordField } from "ely/shadcn";
import { copy } from "../copy/inputs";
import { Section } from "../section";

const MIN = 8;

/** 0015 PasswordField: the eye shows the characters; a new password fills its strength bar and turns vermilion while too short. */
export function Demo() {
  const fresh = signal("");
  const short = () => fresh() !== "" && fresh().length < MIN;
  return (
    <View class="gap-6 w-80">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <PasswordField label={copy.password.login.label} reveal={copy.password.reveal} />
          <PasswordField
            label={copy.password.create.label}
            reveal={copy.password.reveal}
            variant="new"
            invalid={short()}
            hint={short() ? copy.password.error : copy.password.create.hint}
            onChange={({ value }) => fresh.set(value)}
          />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <PasswordField label={copy.password.login.label} reveal={copy.password.reveal} size="small" />
          <PasswordField label={copy.password.login.label} reveal={copy.password.reveal} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <PasswordField label={copy.password.login.label} reveal={copy.password.reveal} value={copy.field.locked.value} disabled />
      </Section>
    </View>
  );
}
