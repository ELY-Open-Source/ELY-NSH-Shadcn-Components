import { signal, Text, View } from "nsh";
import { OtpInput } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy, fill } from "../copy/inputs";
import { Section } from "../section";

const WINDOW = 120;
const RESEND = 42;

/** m:ss of `seconds`. */
function clock(seconds: number): string {
  const s = Math.max(0, seconds);
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
}

/** 0020 OtpInput with its PinInput 0021 variant: type or paste a code; the bar under the cells counts the digits in. */
export function Demo() {
  const verified = signal("");
  const left = signal(WINDOW);
  setInterval(() => left.set(left() - 1), 1000);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4 items-start">
          <OtpInput label={copy.otp.label} onComplete={({ value }) => verified.set(value)} />
          <HStack>
            <Text class="font-mono text-xs text-muted-foreground">{fill(copy.otp.expires, { time: clock(left()) })}</Text>
            <Text class="font-mono text-xs text-muted-foreground">{fill(copy.otp.resend, { time: clock(left() - (WINDOW - RESEND)) })}</Text>
          </HStack>
          <Text class="font-mono text-xs text-foreground">{fill(copy.otp.verified, { code: verified() })}</Text>
          <OtpInput label={copy.pin.label} length={4} variant="pin" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4 items-start">
          <OtpInput label={copy.pin.label} length={4} size="small" />
          <OtpInput label={copy.pin.label} length={4} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="gap-4 items-start">
          <OtpInput label={copy.otp.label} value="482901" invalid />
          <OtpInput label={copy.pin.label} length={4} disabled />
        </View>
      </Section>
    </View>
  );
}
