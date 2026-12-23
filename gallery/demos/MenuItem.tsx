import { signal, Text, View } from "nsh";
import { MenuItem } from "ely/shadcn";
import { copy } from "../copy/links";
import { Section } from "../section";

const ITEMS = copy.menu.items.split(" | ");
const KEYS = copy.menu.shortcuts.split(" | ");

/** 0115 MenuItem: hover slides the vermilion tick in; the erase item reads red, the lock item is unavailable. */
export function Demo() {
  const chosen = signal("");
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="w-80 border border-foreground py-1 bg-card" role="menu">
          {ITEMS.map((name, i) => (
            <MenuItem
              label={name}
              shortcut={KEYS[i] ?? ""}
              description={i === 0 ? copy.menu.description : ""}
              disabled={i === 3}
              variant={i === ITEMS.length - 1 ? "destructive" : undefined}
              onSelect={() => chosen.set(name)}
            />
          ))}
        </View>
      </Section>
      <Text class="font-mono text-xs text-muted-foreground">{chosen()}</Text>
    </View>
  );
}
