import { Text, View } from "nsh";
import { Divider } from "ely/shadcn";
import { copy } from "../copy/layout";
import { Section } from "../section";

/** 0103 Divider: each rule draws out from its middle; the label reads as a section header. */
export function Demo() {
  const words = (word: string) => <Text class="font-mono text-xs text-foreground">{word}</Text>;
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          {words(copy.divider.above)}
          <Divider label={copy.divider.label} />
          {words(copy.divider.below)}
          <Divider variant="heavy" />
          <Divider variant="dotted" label={copy.divider.label} />
          <View class="flex-row items-center gap-3 h-8">
            {words(copy.divider.above)}
            <Divider variant="vertical" />
            {words(copy.divider.below)}
          </View>
        </View>
      </Section>
    </View>
  );
}
