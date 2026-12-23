import { Text, View } from "nsh";
import { Link } from "ely/shadcn";
import { copy } from "../copy/typography";
import { Section } from "../section";

/** 0066 Link: in a sentence, or out of the app with an arrow. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-md items-start gap-6">
          <Text class="text-sm text-foreground">
            {copy.textlink.before} <Link text={copy.textlink.inline} /> {copy.textlink.after}
          </Text>
          <Link text={copy.textlink.external} href="https://nsh.dev/docs" variant="external" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="flex-row flex-wrap gap-6">
          <Link text={copy.textlink.inline} disabled />
          <Link text={copy.textlink.external} variant="external" disabled />
        </View>
      </Section>
    </View>
  );
}
