import { View } from "nsh";
import { SlashMenu } from "ely/shadcn";
import { copy } from "../copy/editors";
import { Section } from "../section";

const s = copy.slashmenu;

/** 0263 SlashMenu: a slash unfolds the commands, typing narrows them, and the hot one turns to ink with its return key. */
export function Demo() {
  const menu = (variant?: "grid") => (
    <SlashMenu label={s.label} placeholder={s.placeholder} commands={s.commands.split(" | ")} descriptions={s.descriptions.split(" | ")} empty={s.empty} variant={variant} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {menu()}
          {menu("grid")}
        </View>
      </Section>
    </View>
  );
}
