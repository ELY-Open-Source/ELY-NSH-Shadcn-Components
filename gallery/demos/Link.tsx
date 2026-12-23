import { View } from "nsh";
import { Link, Text } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/typography";
import { Section } from "../section";

/** 0066 Link: hover draws the vermilion rule; the external look lifts its arrow. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <View class="flex-row flex-wrap items-center">
            <Text text={copy.textlink.before} />
            <Link text={copy.textlink.inline} />
            <Text text={copy.textlink.after} />
          </View>
          <Link text={copy.textlink.external} href="https://nsh.dev/docs" variant="external" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <HStack>
          <Link text={copy.textlink.inline} disabled />
          <Link text={copy.textlink.external} variant="external" disabled />
        </HStack>
      </Section>
    </View>
  );
}
