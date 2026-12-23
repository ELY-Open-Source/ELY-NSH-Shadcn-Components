import { View } from "nsh";
import { MaskedInput } from "ely/shadcn";
import { copy } from "../copy/inputs";
import { Section } from "../section";

const CARD = "#### #### #### ####";
const EXPIRY = "##/##";
const PHONE = "+1 (###) ###-####";

/** 0022 MaskedInput: the digits typed fall into the pattern, whose own characters stay muted. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-6">
          <View class="w-full max-w-xs">
            <MaskedInput label={copy.masked.card.label} mask={CARD} value="424242" />
          </View>
          <View class="w-full max-w-xs">
            <MaskedInput label={copy.masked.expiry.label} mask={EXPIRY} hint={copy.masked.expiry.hint} />
          </View>
          <View class="w-full max-w-xs">
            <MaskedInput label={copy.masked.phone.label} mask={PHONE} value="555014" />
          </View>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-end gap-6">
          <View class="w-48">
            <MaskedInput label={copy.size.small} mask={CARD} value="4242" size="small" />
          </View>
          <View class="w-48">
            <MaskedInput label={copy.size.default} mask={CARD} value="4242" />
          </View>
          <View class="w-48">
            <MaskedInput label={copy.size.large} mask={CARD} value="4242" size="large" />
          </View>
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="flex-row flex-wrap gap-6">
          <View class="w-full max-w-xs">
            <MaskedInput label={copy.masked.card.label} mask={CARD} value="42424242" hint={copy.masked.card.error} invalid />
          </View>
          <View class="w-full max-w-xs">
            <MaskedInput label={copy.masked.card.label} mask={CARD} value="4242424242424242" disabled />
          </View>
        </View>
      </Section>
    </View>
  );
}
