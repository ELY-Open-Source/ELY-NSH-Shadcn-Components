import { View } from "nsh";
import { ConsentForm } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

const TERMS = copy.consent.terms.split(" | ");

/** 0140 ConsentForm: scroll the terms to their end to be able to agree. */
export function Demo() {
  const form = (variant?: "plain") => (
    <ConsentForm
      title={copy.consent.title}
      terms={TERMS}
      required={copy.consent.required_box}
      optional={copy.consent.optional_box}
      accept={copy.consent.accept}
      decline={copy.consent.decline}
      hint={copy.consent.scroll_hint}
      variant={variant}
    />
  );
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-10">
          {form()}
          {form("plain")}
        </View>
      </Section>
    </View>
  );
}
