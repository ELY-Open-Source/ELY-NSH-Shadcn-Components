import { Text, View } from "nsh";
import { Code } from "ely/shadcn";
import { copy } from "../copy/typography";
import { Section } from "../section";

/** 0063 Code: a command inside a sentence, or ids in a list. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-md gap-6">
          <Text class="text-sm text-foreground">
            {copy.code.before} <Code text="ely deploy --prod" /> {copy.code.after}
          </Text>
          <View class="rounded-lg border border-border">
            <View class="flex-row items-center justify-between border-b border-border px-4 py-3">
              <Text class="text-sm text-muted-foreground">{copy.code.commit}</Text>
              <Code text="9f3c1ab" variant="plain" />
            </View>
            <View class="flex-row items-center justify-between px-4 py-3">
              <Text class="text-sm text-muted-foreground">{copy.code.branch}</Text>
              <Code text="feat/edge-cache" variant="plain" />
            </View>
          </View>
        </View>
      </Section>
    </View>
  );
}
