import { View } from "nsh";
import { PasswordField } from "ely/shadcn";
import { copy } from "../copy/inputs";
import { Section } from "../section";

const WORDS = copy.password.words.split(" | ");

/** 0015 PasswordField: the eye shows the characters; a new password has a strength meter. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-6">
          <View class="w-full max-w-xs">
            <PasswordField label={copy.password.login.label} words={WORDS} />
          </View>
          <View class="w-full max-w-xs">
            <PasswordField label={copy.password.create.label} value="acme-web7" hint={copy.password.create.hint} words={WORDS} variant="new" />
          </View>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-end gap-6">
          <View class="w-48">
            <PasswordField label={copy.size.small} value="acme-web7" words={WORDS} size="small" />
          </View>
          <View class="w-48">
            <PasswordField label={copy.size.default} value="acme-web7" words={WORDS} />
          </View>
          <View class="w-48">
            <PasswordField label={copy.size.large} value="acme-web7" words={WORDS} size="large" />
          </View>
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="flex-row flex-wrap gap-6">
          <View class="w-full max-w-xs">
            <PasswordField label={copy.password.login.label} value="acme" hint={copy.password.login.error} words={WORDS} invalid />
          </View>
          <View class="w-full max-w-xs">
            <PasswordField label={copy.password.login.label} value="acme-web7" words={WORDS} disabled />
          </View>
        </View>
      </Section>
    </View>
  );
}
