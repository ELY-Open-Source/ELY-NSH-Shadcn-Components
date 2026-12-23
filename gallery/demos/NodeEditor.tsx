import { View } from "nsh";
import { NodeEditor } from "ely/shadcn";
import { copy } from "../copy/editors";
import { Section } from "../section";

const n = copy.nodeeditor;
const LABELS = [n.add_a11y, n.delete_a11y, n.connect_hint, n.zoom_a11y];

/** 0266 NodeEditor: pulses run the cables from output to input; a module pops in when added and a cable follows the finger to its socket. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <NodeEditor label={n.label} nodes={n.nodes.split(" | ")} ports={n.ports.split(" | ")} labels={LABELS} />
          <NodeEditor label={n.label} nodes={n.nodes.split(" | ")} ports={n.ports.split(" | ")} labels={LABELS} variant="blueprint" />
        </View>
      </Section>
    </View>
  );
}
