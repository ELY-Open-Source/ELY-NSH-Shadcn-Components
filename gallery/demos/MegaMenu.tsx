import { Text, View } from "nsh";
import { MegaMenu } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const TRIGGERS = copy.mega.triggers.split(" | ");
const COLUMNS = copy.mega.columns.split(" | ").map((menu) => menu.split(" / "));
const LINKS = copy.mega.links.split(" | ").map((column) => column.split(" / "));
const NOTES = copy.mega.notes.split(" | ").map((column) => column.split(" / "));
const FEATURE = [copy.mega.feature_title, copy.mega.feature_body, copy.mega.feature_action];

/** 0174 MegaMenu: in the header of a website; a pointer over a name or a press opens its panel. */
export function Demo() {
  const header = (variant?: "columns") => (
    <View class="flex-row flex-wrap items-center gap-x-4 gap-y-1 rounded-xl border border-border px-4 py-2">
      <Text class="text-base font-semibold tracking-tight text-foreground">Acme</Text>
      <MegaMenu class="min-w-72 flex-1" label={copy.mega.label} triggers={TRIGGERS} columns={COLUMNS} links={LINKS} notes={NOTES} feature={FEATURE} variant={variant} />
    </View>
  );
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>{header()}</Section>
      <Section title={copy.looks.columns}>{header("columns")}</Section>
    </View>
  );
}
