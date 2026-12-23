import { signal, View } from "nsh";
import { Button, KeyboardShortcutHelp } from "ely/shadcn";
import { copy } from "../copy/desktop";
import { Section } from "../section";

const s = copy.shortcuts;
const LABELS = [s.title, s.search_placeholder, s.empty, s.close_a11y];
const MEMBERS = [0, 0, 1, 1, 1, 1, 2, 2, 2];

/** 0291 KeyboardShortcutHelp: the filter narrows the rows; pressing a listed shortcut turns its keys to ink for a moment. */
export function Demo() {
  const open = signal(false);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <KeyboardShortcutHelp groups={s.groups.split(" | ")} members={MEMBERS} actions={s.actions.split(" | ")} keys={s.keys.split(" | ")} labels={LABELS} variant="card" />
          <Button label={s.title} variant="primary" onPress={() => open.set(true)} />
          <KeyboardShortcutHelp groups={s.groups.split(" | ")} members={MEMBERS} actions={s.actions.split(" | ")} keys={s.keys.split(" | ")} labels={LABELS} open={open()} onClose={() => open.set(false)} />
        </View>
      </Section>
    </View>
  );
}
