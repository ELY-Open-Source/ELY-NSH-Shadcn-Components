import { View } from "nsh";
import { Tabs } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const PROJECTS = ["acme-web", "acme-docs", "acme-api"];

/** 0166 Tabs: on a track or over a line; with close buttons, closed tabs come back from the plus button. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <View class="w-full max-w-lg">
          <Tabs label={copy.tabset.label} tabs={copy.tabset.tabs.split(" | ")} panels={copy.tabset.panels.split(" | ")} />
        </View>
      </Section>
      <Section title={copy.looks.line}>
        <View class="w-full max-w-lg">
          <Tabs label={copy.tabset.pages_label} tabs={copy.tabset.pages.split(" | ")} panels={copy.tabset.pages_panels.split(" | ")} variant="line" />
        </View>
      </Section>
      <Section title={copy.looks.closable}>
        <View class="w-full max-w-lg gap-8">
          <Tabs label={copy.tabset.open_label} tabs={PROJECTS} panels={copy.tabset.open_panels.split(" | ")} close={copy.tabset.close_a11y} add={copy.tabset.add_a11y} />
          <Tabs label={copy.tabset.open_label} tabs={PROJECTS} panels={copy.tabset.open_panels.split(" | ")} close={copy.tabset.close_a11y} add={copy.tabset.add_a11y} variant="line" />
        </View>
      </Section>
    </View>
  );
}
