import { signal, Text, View } from "nsh";
import { TextField } from "ely/shadcn";
import { copy, fill } from "../copy/inputs";
import { Section } from "../section";

const EMAIL = /^[^@\s]+@[^@\s]+\.[^@\s]+$/;

/** 0013 TextField with its Email 0017, Phone 0018 and Url 0019 variants: type, submit with return; a bad address turns the box vermilion. */
export function Demo() {
  const submitted = signal("");
  const email = signal("");
  const bad = () => email() !== "" && !EMAIL.test(email());
  const submit = ({ value }: { value: string }) => submitted.set(value);
  return (
    <View class="gap-6 w-80">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <TextField label={copy.field.name.label} placeholder={copy.field.name.placeholder} hint={copy.field.name.hint} onSubmit={submit} />
          <TextField
            label={copy.field.email.label}
            placeholder={copy.field.email.placeholder}
            variant="email"
            invalid={bad()}
            hint={bad() ? copy.field.email.error : ""}
            onChange={({ value }) => email.set(value)}
            onSubmit={submit}
          />
          <TextField label={copy.field.phone.label} placeholder={copy.field.phone.placeholder} variant="phone" onSubmit={submit} />
          <TextField label={copy.field.url.label} placeholder={copy.field.url.placeholder} variant="url" onSubmit={submit} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <TextField label={copy.field.name.label} placeholder={copy.field.name.placeholder} size="small" />
          <TextField label={copy.field.name.label} placeholder={copy.field.name.placeholder} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="gap-4">
          <TextField label={copy.field.locked.label} value={copy.field.locked.value} disabled />
          <Text class="font-mono text-xs text-foreground">{fill(copy.field.value, { value: submitted() })}</Text>
        </View>
      </Section>
    </View>
  );
}
