import { signal, View } from "nsh";
import { Button, KeyboardShortcutHelp } from "ely/shadcn";
import { copy } from "../copy/desktop";
import { Section } from "../section";

const s = copy.shortcuts;
const SHORTCUTS = {
  groups: s.groups.split(" | "),
  members: [0, 0, 0, 1, 1, 1, 2, 2, 2],
  actions: s.actions.split(" | "),
  keys: ["Ctrl+K", "Ctrl+P", "Ctrl+,", "Ctrl+Shift+D", "Ctrl+Shift+R", "Ctrl+Shift+Z", "Ctrl+B", "Ctrl+J", "Ctrl+Shift+L"],
  labels: [s.title, s.search_placeholder, s.empty, s.close_a11y, s.clear_a11y],
};

/** 0291 KeyboardShortcutHelp: search by action or by key; press a listed shortcut to see it light up. */
export function Demo() {
  const open = signal(false);
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <View class="flex-row">
            <Button label={s.open} variant="outline" onPress={() => open.set(true)} />
          </View>
          <KeyboardShortcutHelp {...SHORTCUTS} open={open()} onClose={() => open.set(false)} />
          <View class="w-full max-w-lg">
            <KeyboardShortcutHelp {...SHORTCUTS} labels={[s.title, s.search_placeholder, s.empty, "", s.clear_a11y]} variant="card" />
          </View>
        </View>
      </Section>
    </View>
  );
}
