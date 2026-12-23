import { signal, Text, View } from "nsh";
import { ConsentForm } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

const TERMS = copy.consent.terms.split(" | ");

/** 0140 ConsentForm: the gauge follows the scroll natively; accept wakes at the end with the required box. */
export function Demo() {
  const answer = signal("");
  const form = (variant?: "ink") => (
    <ConsentForm title={copy.consent.title} terms={TERMS} required={copy.consent.required_box} optional={copy.consent.optional_box} accept={copy.consent.accept} decline={copy.consent.decline} hint={copy.consent.scroll_hint} variant={variant} onAccept={() => answer.set(copy.consent.accept)} onDecline={() => answer.set(copy.consent.decline)} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {form()}
          {form("ink")}
        </View>
      </Section>
      {answer() ? <Text class="font-mono text-xs text-foreground">{answer()}</Text> : null}
    </View>
  );
}
