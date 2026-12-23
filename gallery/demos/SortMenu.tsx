import { signal, Text, View } from "nsh";
import { SortMenu } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

const KEYS = copy.sort.keys.split(" | ");

/** 0134 SortMenu: the arrow turns as the direction flips; the list drops one step in. */
export function Demo() {
  const key = signal(0);
  const down = signal(false);
  const menu = (variant?: "bare") => (
    <SortMenu label={copy.sort.label} keys={KEYS} value={key()} direction={down() ? "descending" : "ascending"} ascending={copy.sort.ascending} descending={copy.sort.descending} trigger={copy.sort.trigger_a11y} variant={variant} onChange={({ key: k, descending }) => { key.set(k); down.set(descending); }} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-4">
          {menu()}
          {menu("bare")}
        </View>
      </Section>
      <Text class="font-mono text-xs text-foreground">{`${KEYS[key()]} ${down() ? copy.sort.descending : copy.sort.ascending}`}</Text>
    </View>
  );
}
