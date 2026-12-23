import { Text, View } from "nsh";
import { BackButton } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/links";
import { Section } from "../section";

const WORDS = { label: copy.back.label, announce: copy.back.a11y, parent: copy.back.parent };

/** 0117 BackButton: a button above a page, or the previous screen's name in a navigation bar. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <View class="flex-row items-center gap-3">
            <BackButton {...WORDS} />
            <Text class="text-lg font-semibold text-foreground">acme-web</Text>
          </View>
          <View class="h-12 w-full max-w-sm flex-row items-center justify-between rounded-lg border border-border px-1">
            <View class="flex-1 items-start">
              <BackButton {...WORDS} variant="ghost" />
            </View>
            <Text class="text-sm font-medium text-foreground">acme-web</Text>
            <View class="flex-1" />
          </View>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <BackButton {...WORDS} size="small" />
          <BackButton {...WORDS} />
          <BackButton {...WORDS} size="large" />
        </HStack>
      </Section>
    </View>
  );
}
