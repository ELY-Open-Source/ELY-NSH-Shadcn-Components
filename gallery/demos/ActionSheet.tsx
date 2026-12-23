import { signal, Text, View } from "nsh";
import { ActionSheet, Button } from "ely/shadcn";
import { copy } from "../copy/overlays";
import { Section } from "../section";

const ACTIONS = copy.actionsheet.actions.split(" | ");

/** 0185 ActionSheet: on a phone it rises from the bottom edge; on a wide screen it drops in at the centre. */
export function Demo() {
  const open = signal<"" | "grouped" | "joined">("");
  const last = signal("");
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-3">
          <Button label={copy.actionsheet.open} variant="primary" onPress={() => open.set("grouped")} />
          <Button label={copy.actionsheet.open} variant="outline" onPress={() => open.set("joined")} />
        </View>
      </Section>
      <Text class="font-mono text-xs text-foreground">{last()}</Text>
      <ActionSheet open={open() !== ""} title={copy.actionsheet.title} message={copy.actionsheet.message} actions={ACTIONS} danger={copy.actionsheet.danger} cancel={copy.actionsheet.cancel} variant={open() === "joined" ? "joined" : undefined} onSelect={({ index }) => { last.set(ACTIONS[index]); open.set(""); }} onCancel={() => open.set("")} />
    </View>
  );
}
