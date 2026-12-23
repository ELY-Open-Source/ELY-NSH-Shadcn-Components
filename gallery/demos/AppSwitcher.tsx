import { View } from "nsh";
import { AppSwitcher } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const APPS = copy.switcher.apps.split(" | ");
const ABOUT = copy.switcher.descriptions.split(" | ");
const CURRENT = APPS.indexOf(copy.switcher.current);

/** 0179 AppSwitcher: the key's four squares turn a quarter as the app tiles drop in. */
export function Demo() {
  const switcher = (variant?: "strip") => <AppSwitcher label={copy.switcher.label} apps={APPS} descriptions={ABOUT} current={CURRENT} open={copy.switcher.open_a11y} variant={variant} />;
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-6">
          {switcher()}
          {switcher("strip")}
        </View>
      </Section>
    </View>
  );
}
