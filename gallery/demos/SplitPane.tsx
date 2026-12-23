import { View } from "nsh";
import { SplitPane } from "ely/shadcn";
import { copy } from "../copy/desktop";
import { Section } from "../section";

const s = copy.splitpane;

/** 0286 SplitPane: the grip turns red while held and both share readouts count with the drag. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <SplitPane label={s.handle_a11y} panes={s.panes.split(" | ")} bodies={s.bodies.split(" | ")} />
          <SplitPane label={s.handle_a11y} panes={s.panes.split(" | ")} bodies={s.bodies.split(" | ")} variant="rows" />
        </View>
      </Section>
    </View>
  );
}
