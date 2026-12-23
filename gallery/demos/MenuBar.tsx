import { View } from "nsh";
import { MenuBar } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const MENUS = copy.menubar.menus.split(" | ");
const ITEMS = copy.menubar.items.split(" | ").map((menu) => menu.split(" / "));
const KEYS = copy.menubar.shortcuts.split("|").map((menu) => menu.split("/").map((key) => key.trim()));

/** 0168 MenuBar: once a menu is open, the pointer or the arrow keys move it along the bar. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <MenuBar label={copy.menubar.label} menus={MENUS} items={ITEMS} shortcuts={KEYS} />
          <MenuBar label={copy.menubar.label} menus={MENUS} items={ITEMS} shortcuts={KEYS} variant="ink" />
        </View>
      </Section>
    </View>
  );
}
