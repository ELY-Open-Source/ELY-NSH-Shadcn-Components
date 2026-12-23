import { View } from "nsh";
import { InputAffix } from "ely/shadcn";
import { copy } from "../copy/inputs";
import { Section } from "../section";

/** 0023 InputAffix: a protocol, a domain, a sign or a currency around what is typed. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-6">
          <View class="w-full max-w-xs">
            <InputAffix label={copy.affix.domain.label} placeholder={copy.affix.domain.placeholder} prefix="https://" />
          </View>
          <View class="w-full max-w-xs">
            <InputAffix label={copy.affix.url.label} value="acme-web" suffix=".example.app" />
          </View>
          <View class="w-full max-w-xs">
            <InputAffix label={copy.affix.budget.label} value="250.00" prefix="$" suffix="USD" hint={copy.affix.budget.hint} />
          </View>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-end gap-6">
          <View class="w-48">
            <InputAffix label={copy.size.small} value="250.00" prefix="$" suffix="USD" size="small" />
          </View>
          <View class="w-48">
            <InputAffix label={copy.size.default} value="250.00" prefix="$" suffix="USD" />
          </View>
          <View class="w-48">
            <InputAffix label={copy.size.large} value="250.00" prefix="$" suffix="USD" size="large" />
          </View>
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="w-full max-w-xs">
          <InputAffix label={copy.affix.url.label} value="acme-web" suffix=".example.app" disabled />
        </View>
      </Section>
    </View>
  );
}
