import { View } from "nsh";
import { CommandPalette } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const GROUPS = copy.palette.groups.split(" | ");
const COMMANDS = [copy.palette.pages, copy.palette.actions, copy.palette.team].map((commands) => commands.split(" | "));
const SHORTCUTS = [["G D", "G O", "G U"], ["⌘N", "⇧⌘R", ""], ["⌘I", ""]];

/** 0171 CommandPalette: in the page, or over it from a button and ⌘K. */
export function Demo() {
  const palette = (variant: "inline" | "modal") => (
    <CommandPalette
      label={copy.palette.label}
      trigger={copy.palette.open}
      placeholder={copy.palette.placeholder}
      groups={GROUPS}
      commands={COMMANDS}
      shortcuts={SHORTCUTS}
      empty={copy.palette.empty}
      variant={variant}
    />
  );
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <View class="w-full max-w-md">{palette("inline")}</View>
      </Section>
      <Section title={copy.looks.button}>{palette("modal")}</Section>
    </View>
  );
}
