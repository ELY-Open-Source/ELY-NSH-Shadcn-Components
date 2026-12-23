import { View } from "nsh";
import { DockLayout } from "ely/shadcn";
import { copy } from "../copy/desktop";
import { Section } from "../section";

const d = copy.dock;
const LABELS = [d.close_a11y, d.drop];

/** 0287 DockLayout: drag a tab onto another group, a group's edge or the bottom dock; the dashed red target shows where it lands. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <DockLayout label={d.label} panels={d.panels.split(" | ")} bodies={d.bodies.split(" | ")} labels={LABELS} />
          <DockLayout label={d.label} panels={d.panels.split(" | ")} bodies={d.bodies.split(" | ")} labels={LABELS} variant="flush" />
        </View>
      </Section>
    </View>
  );
}
