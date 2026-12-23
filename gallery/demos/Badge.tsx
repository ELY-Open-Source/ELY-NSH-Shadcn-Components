import { View } from "nsh";
import { Badge } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy, fill } from "../copy/feedback";
import { Section } from "../section";

/** 0073 Badge: ink, vermilion and hairline marks; the live mark pulses its LED. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <HStack>
          <Badge label={copy.badge.new} />
          <Badge label={copy.badge.beta} variant="default" />
          <Badge label="12" announce={fill(copy.badge.count, { n: 12 })} variant="outline" />
          <Badge label={copy.badge.live} variant="live" />
        </HStack>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <Badge label={copy.badge.new} size="small" />
          <Badge label={copy.badge.live} variant="live" size="large" />
        </HStack>
      </Section>
    </View>
  );
}
