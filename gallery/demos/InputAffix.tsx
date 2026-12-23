import { View } from "nsh";
import { InputAffix } from "ely/shadcn";
import { copy } from "../copy/inputs";
import { Section } from "../section";

/** 0023 InputAffix: fixed units and prefixes beside the text. */
export function Demo() {
  return (
    <View class="gap-6 w-80">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <InputAffix label={copy.affix.freq.label} placeholder={copy.affix.freq.placeholder} suffix={copy.affix.freq.suffix} />
          <InputAffix label={copy.affix.price.label} prefix={copy.affix.price.prefix} suffix={copy.affix.price.suffix} />
          <InputAffix label={copy.affix.site.label} prefix={copy.affix.site.prefix} placeholder={copy.affix.site.placeholder} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <InputAffix label={copy.affix.freq.label} placeholder={copy.affix.freq.placeholder} suffix={copy.affix.freq.suffix} size="small" />
          <InputAffix label={copy.affix.freq.label} placeholder={copy.affix.freq.placeholder} suffix={copy.affix.freq.suffix} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <InputAffix label={copy.affix.price.label} prefix={copy.affix.price.prefix} suffix={copy.affix.price.suffix} disabled />
      </Section>
    </View>
  );
}
