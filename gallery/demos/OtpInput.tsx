import { View } from "nsh";
import { OtpInput } from "ely/shadcn";
import { copy, fill } from "../copy/inputs";
import { Section } from "../section";

const EMAIL = "alex@example.com";

/** 0020 OtpInput, with 0021 PinInput as its pin variant. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <OtpInput label={copy.otp.label} hint={fill(copy.otp.hint, { email: EMAIL })} />
          <OtpInput label={copy.pin.label} length={4} variant="pin" />
          <OtpInput label={copy.letters.label} length={8} variant="letters" value="K7QX" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-end gap-8">
          <OtpInput label={copy.size.small} length={4} value="48" size="small" />
          <OtpInput label={copy.size.default} length={4} value="48" />
          <OtpInput label={copy.size.large} length={4} value="48" size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="gap-6">
          <OtpInput label={copy.otp.label} value="482901" hint={copy.otp.error} invalid />
          <OtpInput label={copy.pin.label} length={4} value="4829" variant="pin" disabled />
        </View>
      </Section>
    </View>
  );
}
