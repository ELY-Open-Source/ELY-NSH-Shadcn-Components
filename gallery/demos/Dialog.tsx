import { signal, Text, View } from "nsh";
import { Button, Dialog } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy, fill } from "../copy/overlays";
import { Section } from "../section";

const RECORD = "R-0042";

/** 0181 Dialog: open it, then confirm, cancel, press the backdrop or press Escape. */
export function Demo() {
  const open = signal(false);
  const last = signal("");
  const done = (action: string) => {
    last.set(action);
    open.set(false);
  };
  return (
    <View class="gap-6">
      <Section title={copy.sections.states}>
        <View class="gap-2 items-start">
          <Button label={copy.dialog.open} variant="default" onPress={() => open.set(true)} />
          <Text class="font-mono text-xs text-foreground">{fill(copy.dialog.last, { action: last() })}</Text>
        </View>
      </Section>
      <Dialog open={open()} title={copy.dialog.title} variant="destructive" onClose={() => done(copy.dialog.kept)}>
        <Text class="font-mono text-xs text-card-foreground">{fill(copy.dialog.body, { id: RECORD })}</Text>
        <HStack>
          <Button label={copy.dialog.cancel} variant="ghost" onPress={() => done(copy.dialog.kept)} />
          <Button label={copy.dialog.confirm} variant="default" onPress={() => done(copy.dialog.deleted)} />
        </HStack>
      </Dialog>
    </View>
  );
}
