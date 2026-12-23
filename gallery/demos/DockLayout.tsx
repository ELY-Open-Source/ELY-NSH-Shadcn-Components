import { View } from "nsh";
import { DockLayout } from "ely/shadcn";
import { copy } from "../copy/desktop";
import { Section } from "../section";

const PANELS = copy.dock.panels.split(" | ");
const BODIES = copy.dock.bodies.split(" | ");
const LABELS = [copy.dock.close_a11y, copy.dock.drop];

/** 0287 DockLayout: drag a tab onto another group, onto a group's edge or into the dock at the bottom. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <DockLayout label={copy.dock.label} panels={PANELS} bodies={BODIES} labels={LABELS} />
          <DockLayout label={copy.dock.label} panels={PANELS} bodies={BODIES} labels={LABELS} variant="flush" />
        </View>
      </Section>
    </View>
  );
}
