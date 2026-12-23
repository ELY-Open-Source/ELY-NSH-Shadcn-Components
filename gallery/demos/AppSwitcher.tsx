import { View } from "nsh";
import { AppSwitcher } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const APPS = copy.switcher.apps.split(" | ");
const ABOUT = copy.switcher.descriptions.split(" | ");
const GLYPHS = ["upload", "activity", "folder", "bell", "creditCard"] as const;

/** 0179 AppSwitcher: the apps as tiles or as a list, the one in use on the button. */
export function Demo() {
  const switcher = (variant?: "list") => (
    <AppSwitcher label={copy.switcher.label} apps={APPS} descriptions={ABOUT} glyphs={[...GLYPHS]} open={copy.switcher.open_a11y} variant={variant} />
  );
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>{switcher()}</Section>
      <Section title={copy.looks.list}>{switcher("list")}</Section>
    </View>
  );
}
