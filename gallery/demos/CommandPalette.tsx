import { View } from "nsh";
import { CommandPalette } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const GROUPS = copy.palette.groups.split(" | ");
const ROWS = copy.palette.commands.split(" | ").map((row) => row.split(" / "));
const KEYS = copy.palette.shortcuts.split("|").map((key) => key.trim());
const grouped = (values: string[]) => GROUPS.map((_, g) => values.filter((_, i) => Number(ROWS[i][0]) === g));

/** 0171 CommandPalette: ⌘K drops the panel in; typing narrows the commands and the highlighted row lights its tick. */
export function Demo() {
  const palette = (variant?: "inline") => (
    <CommandPalette label={copy.palette.label} trigger={copy.palette.open} placeholder={copy.palette.placeholder} groups={GROUPS} commands={grouped(ROWS.map((row) => row[1]))} shortcuts={grouped(KEYS)} empty={copy.palette.empty} variant={variant} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6 w-full max-w-96">
          {palette()}
          {palette("inline")}
        </View>
      </Section>
    </View>
  );
}
