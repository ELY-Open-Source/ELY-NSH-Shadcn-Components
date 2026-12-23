import { View } from "nsh";
import { DropdownMenu } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const ITEMS = copy.dropdown.items.split(" | ");

/** 0170 DropdownMenu: the chosen name rises into the key; its row's check scales in. */
export function Demo() {
  const menu = (variant?: "quiet", size?: "small" | "large") => (
    <DropdownMenu label={copy.dropdown.label} trigger={copy.dropdown.trigger} items={ITEMS} checked={copy.dropdown.checked_a11y} variant={variant} size={size} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-4">
          {menu()}
          {menu("quiet")}
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap gap-4">
          {menu(undefined, "small")}
          {menu(undefined, "large")}
        </View>
      </Section>
    </View>
  );
}
