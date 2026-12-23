import { Text, View } from "nsh";
import { MenuBar } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const MENUS = copy.menubar.menus.split(" | ");
const ITEMS = [copy.menubar.file, copy.menubar.edit, copy.menubar.view, copy.menubar.help].map((items) => items.split(" | "));
const SHORTCUTS = [["⌘N", "⌘O", "", "⇧⌘E"], ["⌘Z", "⇧⌘Z", "⌘C", "⌘V"], ["⌘B", "⌘J", "⌃⌘F"], ["", "⌘/"]];

/** 0168 MenuBar: once a menu is open, the pointer and the arrow keys move along the bar. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <MenuBar label={copy.menubar.label} menus={MENUS} items={ITEMS} shortcuts={SHORTCUTS} />
      </Section>
      <Section title={copy.looks.quiet}>
        <View class="w-full max-w-lg flex-row items-center gap-4 rounded-xl border border-border bg-card px-4 py-2">
          <Text class="text-sm font-semibold text-foreground">Acme</Text>
          <MenuBar label={copy.menubar.label} menus={MENUS} items={ITEMS} shortcuts={SHORTCUTS} variant="ghost" />
        </View>
      </Section>
    </View>
  );
}
