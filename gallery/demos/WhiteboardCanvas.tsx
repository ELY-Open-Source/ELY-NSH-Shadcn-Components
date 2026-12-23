import { View } from "nsh";
import { WhiteboardCanvas } from "ely/shadcn";
import { copy } from "../copy/editors";
import { Section } from "../section";

const w = copy.whiteboard;
const NAMES = w.tools_a11y.split(" | ");
const LABELS = [w.undo_a11y, w.redo_a11y, w.clear_a11y, w.zoom_a11y];

// A request on its way: browser, edge and origin, and the cached answer straight back.
const FLOW = [
  [3, 212, 72, 312, 128],
  [2, 312, 100, 372, 100],
  [1, 362, 94, 372, 100, 362, 106],
  [4, 372, 66, 484, 134],
  [2, 428, 134, 428, 186],
  [1, 422, 176, 428, 186, 434, 176],
  [3, 372, 186, 484, 238],
  [1, 398, 128, 380, 146, 352, 156, 318, 158, 288, 150, 270, 138],
  [1, 284, 136, 270, 138, 274, 152],
];

/** 0265 WhiteboardCanvas: draw with the tools at the foot of the board, move shapes, pin notes, undo. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <WhiteboardCanvas label={w.label} names={NAMES} labels={LABELS} shapes={FLOW} note={w.sample_note} />
      </Section>
      <Section title={copy.looks.ruled}>
        <WhiteboardCanvas label={w.label} names={NAMES} labels={LABELS} variant="ruled" size="small" />
      </Section>
    </View>
  );
}
