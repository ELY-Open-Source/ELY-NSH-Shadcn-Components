import { View } from "nsh";
import { SortMenu } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

const KEYS = copy.sort.keys.split(" | ");

/** 0134 SortMenu: choose a field and a direction. */
export function Demo() {
  const menu = (variant?: "ghost") => (
    <SortMenu label={copy.sort.label} keys={KEYS} direction="descending" ascending={copy.sort.ascending} descending={copy.sort.descending} trigger={copy.sort.trigger_a11y} variant={variant} />
  );
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-4">
          {menu()}
          {menu("ghost")}
        </View>
      </Section>
    </View>
  );
}
