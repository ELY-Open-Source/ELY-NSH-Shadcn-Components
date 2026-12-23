import { View } from "nsh";
import { Logo } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/media";
import { Section } from "../section";

const NAME = "ELY NSH Shadcn";

/** 0091 Logo: the library's mark with its name, alone, and on a tile for the head of a sidebar. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <HStack size="large">
          <Logo mark={NAME} label={NAME} />
          <Logo label={NAME} variant="mark" />
          <Logo mark={NAME} tagline={copy.logo.tagline} label={NAME} variant="tile" />
        </HStack>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <Logo mark={NAME} tagline={copy.logo.tagline} label={NAME} size="small" />
          <Logo mark={NAME} tagline={copy.logo.tagline} label={NAME} />
          <Logo mark={NAME} tagline={copy.logo.tagline} label={NAME} size="large" />
        </View>
      </Section>
    </View>
  );
}
