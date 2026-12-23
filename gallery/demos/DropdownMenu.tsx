import { View } from "nsh";
import { DropdownMenu } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const ENVIRONMENTS = copy.dropdown.environments.split(" | ");
const SORTS = copy.dropdown.sorts.split(" | ");

/** 0170 DropdownMenu: a filter with its name on the button, and the order of a list without one. */
export function Demo() {
  const environment = (size?: "small" | "large") => (
    <DropdownMenu label={copy.dropdown.environment_label} trigger={copy.dropdown.environment} items={ENVIRONMENTS} value={1} size={size} />
  );
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap items-center gap-2">
          {environment()}
          <DropdownMenu label={copy.dropdown.sort_label} trigger={copy.dropdown.sort} items={SORTS} variant="ghost" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-center gap-2">
          {environment("small")}
          {environment()}
          {environment("large")}
        </View>
      </Section>
    </View>
  );
}
