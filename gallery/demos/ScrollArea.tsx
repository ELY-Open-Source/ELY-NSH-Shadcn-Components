import { Text, View } from "nsh";
import { ScrollArea } from "ely/shadcn";
import { copy } from "../copy/layout";
import { Section } from "../section";

const LINES = copy.scroll.items.split(" | ");

/** 0106 ScrollArea: scroll the log; the vermilion carriage rides the rail with the offset. */
export function Demo() {
  const log = () =>
    [...LINES, ...LINES].map((line) => <Text class="font-mono text-xs text-foreground px-3 py-2 border-b border-border">{line}</Text>);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <ScrollArea label={copy.scroll.label}>{log()}</ScrollArea>
          <ScrollArea label={copy.scroll.label} variant="native" size="small">{log()}</ScrollArea>
        </View>
      </Section>
    </View>
  );
}
