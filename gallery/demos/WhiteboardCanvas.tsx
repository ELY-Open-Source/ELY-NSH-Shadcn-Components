import { View } from "nsh";
import { WhiteboardCanvas } from "ely/shadcn";
import { copy } from "../copy/editors";
import { Section } from "../section";

const w = copy.whiteboard;
const LABELS = [w.undo_a11y, w.redo_a11y, w.clear, w.zoom_a11y];

/** 0265 WhiteboardCanvas: a shape runs vermilion while drawn and settles to ink; notes drop onto the board with a pin. */
export function Demo() {
  const board = (variant?: "ruled") => (
    <WhiteboardCanvas label={w.label} tools={w.tools.split(" | ")} names={w.tools_a11y.split(" | ")} labels={LABELS} note={w.sample_note} variant={variant} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {board()}
          {board("ruled")}
        </View>
      </Section>
    </View>
  );
}
