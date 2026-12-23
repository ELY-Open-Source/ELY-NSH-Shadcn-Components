import { View } from "nsh";
import { SlashMenu } from "ely/shadcn";
import { copy } from "../copy/editors";
import { Section } from "../section";

const { label, placeholder, empty } = copy.slashmenu;
const COMMANDS = copy.slashmenu.commands.split(" | ");
const DESCRIPTIONS = copy.slashmenu.descriptions.split(" | ");

/** 0263 SlashMenu: / opens the commands, letters narrow them and Return runs the highlighted one. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <View class="h-72 w-full max-w-md">
          <SlashMenu label={label} value="/" placeholder={placeholder} commands={COMMANDS} descriptions={DESCRIPTIONS} empty={empty} />
        </View>
      </Section>
      <Section title={copy.looks.tiles}>
        <View class="h-72 w-full max-w-md">
          <SlashMenu label={label} value="/" placeholder={placeholder} commands={COMMANDS} descriptions={DESCRIPTIONS} empty={empty} variant="grid" />
        </View>
      </Section>
    </View>
  );
}
