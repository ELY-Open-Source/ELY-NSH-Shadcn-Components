import { View } from "nsh";
import { Menu } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const GROUPS = copy.menu_list.groups.split(" | ");
const ROWS = copy.menu_list.items.split(" | ").map((row) => row.split(" / "));
const KEYS = copy.menu_list.shortcuts.split("|").map((key) => key.trim());
const grouped = <T,>(values: T[]) => GROUPS.map((_, g) => values.filter((_, i) => Number(ROWS[i][0]) === g));
const CONTEXT = copy.context.items.split(" | ");
const CONTEXT_KEYS = copy.context.shortcuts.split(" | ");

/** 0167 Menu: the key's chevron turns as the rows drop in; the context look opens on a right click or a held finger. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <Menu label={copy.menu_list.label} trigger={copy.menu_list.trigger} groups={GROUPS} items={grouped(ROWS.map((row) => row[1]))} shortcuts={grouped(KEYS)} disabled={[copy.menu_list.disabled]} danger={[copy.menu_list.danger]} />
          <View class="w-full max-w-96">
            <Menu label={copy.context.label} trigger={copy.context.target} groups={[""]} items={[CONTEXT]} shortcuts={[CONTEXT_KEYS]} danger={[copy.context.danger]} variant="context" />
          </View>
        </View>
      </Section>
    </View>
  );
}
