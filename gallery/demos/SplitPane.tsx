import { View } from "nsh";
import { SplitPane } from "ely/shadcn";
import { copy } from "../copy/desktop";
import { Section } from "../section";

const PANES = copy.splitpane.panes.split(" | ");
const BODIES = copy.splitpane.bodies.split(" | ");

/** 0286 SplitPane: drag the grip, or move it with the arrow keys; a double click evens the panes out. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <SplitPane label={copy.splitpane.handle_a11y} panes={PANES} bodies={BODIES} />
          <SplitPane label={copy.splitpane.handle_a11y} panes={PANES} bodies={BODIES} variant="rows" />
        </View>
      </Section>
    </View>
  );
}
