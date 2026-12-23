import { signal, View } from "nsh";
import { TextField } from "ely/shadcn";
import { copy } from "../copy/inputs";
import { Section } from "../section";

const EMAIL = /^[^@\s]+@[^@\s]+\.[^@\s]+$/;

/** 0013 TextField, with 0017 EmailField, 0018 PhoneField and 0019 UrlField as its variants. */
export function Demo() {
  const email = signal("");
  const wrong = () => email() !== "" && !EMAIL.test(email());
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-6">
          <View class="w-full max-w-xs">
            <TextField label={copy.field.name.label} placeholder={copy.field.name.placeholder} hint={copy.field.name.hint} />
          </View>
          <View class="w-full max-w-xs">
            <TextField
              label={copy.field.email.label}
              placeholder={copy.field.email.placeholder}
              variant="email"
              invalid={wrong()}
              hint={wrong() ? copy.field.email.error : ""}
              onChange={({ value }) => email.set(value)}
            />
          </View>
          <View class="w-full max-w-xs">
            <TextField label={copy.field.phone.label} placeholder={copy.field.phone.placeholder} variant="phone" />
          </View>
          <View class="w-full max-w-xs">
            <TextField label={copy.field.url.label} placeholder={copy.field.url.placeholder} variant="url" />
          </View>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-end gap-6">
          <View class="w-48">
            <TextField label={copy.size.small} placeholder={copy.field.name.placeholder} size="small" />
          </View>
          <View class="w-48">
            <TextField label={copy.size.default} placeholder={copy.field.name.placeholder} />
          </View>
          <View class="w-48">
            <TextField label={copy.size.large} placeholder={copy.field.name.placeholder} size="large" />
          </View>
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="flex-row flex-wrap gap-6">
          <View class="w-full max-w-xs">
            <TextField label={copy.field.name.label} value="Acme Web" hint={copy.field.name.error} invalid />
          </View>
          <View class="w-full max-w-xs">
            <TextField label={copy.field.locked.label} value="prj_7Gw5ZMXq9V3k" disabled />
          </View>
        </View>
      </Section>
    </View>
  );
}
