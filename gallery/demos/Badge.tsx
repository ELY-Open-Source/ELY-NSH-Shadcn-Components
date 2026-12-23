import { View } from "nsh";
import { Badge } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy, fill } from "../copy/feedback";
import { Section } from "../section";

/** 0073 Badge: a word or a count beside a name; the live look pulses its dot. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <HStack>
          <Badge label={copy.badge.new} />
          <Badge label={copy.badge.beta} variant="secondary" />
          <Badge label={copy.badge.failed} variant="destructive" />
          <Badge label={copy.badge.preview} variant="outline" />
          <Badge label={copy.badge.live} variant="live" />
          <Badge label="12" announce={fill(copy.badge.count, { n: 12 })} variant="secondary" />
        </HStack>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <Badge label={copy.badge.preview} variant="secondary" size="small" />
          <Badge label={copy.badge.preview} variant="secondary" />
          <Badge label={copy.badge.preview} variant="secondary" size="large" />
        </HStack>
      </Section>
    </View>
  );
}
