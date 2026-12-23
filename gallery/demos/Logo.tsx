import { View } from "nsh";
import { Logo } from "ely/shadcn";
import { copy } from "../copy/media";
import { Section } from "../section";

/** 0091 Logo: the mark's frame plots in side by side and its center lands last. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <Logo mark={copy.logo.mark} tagline={copy.logo.tagline} label={copy.logo.label} />
          <Logo label={copy.logo.label} variant="mark" />
          <Logo mark={copy.logo.mark} label={copy.logo.label} variant="stamp" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <Logo mark={copy.logo.mark} tagline={copy.logo.tagline} label={copy.logo.label} size="small" />
          <Logo mark={copy.logo.mark} tagline={copy.logo.tagline} label={copy.logo.label} size="large" />
        </View>
      </Section>
    </View>
  );
}
