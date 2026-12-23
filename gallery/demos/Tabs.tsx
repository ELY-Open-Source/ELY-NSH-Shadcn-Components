import { View } from "nsh";
import { Tabs } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const TABS = copy.tabset.tabs.split(" | ");
const PANELS = copy.tabset.panels.split(" | ");

/** 0166 Tabs: the panel slides in from the side of the chosen tab; closed tabs come back from the add key. */
export function Demo() {
  const set = (variant?: "folder") => <Tabs label={copy.tabset.label} tabs={TABS} panels={PANELS} close={copy.tabset.close_a11y} add={copy.tabset.add_a11y} variant={variant} />;
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {set()}
          {set("folder")}
        </View>
      </Section>
    </View>
  );
}
