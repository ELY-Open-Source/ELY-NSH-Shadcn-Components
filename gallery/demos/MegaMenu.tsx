import { View } from "nsh";
import { MegaMenu } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const TRIGGERS = copy.mega.triggers.split(" | ");
const COLUMNS = copy.mega.columns.split(" | ").map((panel) => panel.split(" / "));
const LINKS = copy.mega.links.split(" | ").map((column) => column.split(" / "));
const FEATURE = [copy.mega.feature_title, copy.mega.feature_body, copy.mega.feature_action];

/** 0174 MegaMenu: the pointer over a name opens its panel; links draw a vermilion underline. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <MegaMenu label={copy.mega.label} triggers={TRIGGERS} columns={COLUMNS} links={LINKS} feature={FEATURE} />
          <MegaMenu label={copy.mega.label} triggers={TRIGGERS} columns={COLUMNS} links={LINKS} variant="columns" />
        </View>
      </Section>
    </View>
  );
}
