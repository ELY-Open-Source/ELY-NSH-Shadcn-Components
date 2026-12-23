import { Text, View } from "nsh";
import { Divider, ScrollArea } from "ely/shadcn";
import { copy } from "../copy/layout";
import { Section } from "../section";

const RELEASES = Array.from({ length: 24 }, (_, i) => `v2.${24 - i}.0`);

/** 0106 ScrollArea: move the pointer over a list or scroll it to see its thumb; the frame is the app's own. */
export function Demo() {
  const list = (variant?: "native") => (
    <ScrollArea class="w-56 rounded-lg border border-border" label={copy.scroll.title} variant={variant}>
      <View class="p-4">
        <Text class="pb-3 text-sm font-medium text-foreground">{copy.scroll.title}</Text>
        {RELEASES.map((release) => (
          <View>
            <Text class="py-2 text-sm text-foreground">{release}</Text>
            <Divider />
          </View>
        ))}
      </View>
    </ScrollArea>
  );
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-6">
          {list()}
          {list("native")}
        </View>
      </Section>
    </View>
  );
}
