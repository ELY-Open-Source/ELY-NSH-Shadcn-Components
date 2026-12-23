import { View } from "nsh";
import { NodeEditor } from "ely/shadcn";
import { copy } from "../copy/editors";
import { Section } from "../section";

const n = copy.nodeeditor;
const NODES = n.nodes.split(" | ");
const PORTS = n.ports.split(" | ");
const LABELS = [n.add_a11y, n.delete_a11y, n.connect_hint, n.zoom_a11y];

/** 0266 NodeEditor: drag a step by its title and a cable from an output to an input. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <NodeEditor label={n.label} nodes={NODES} ports={PORTS} labels={LABELS} />
      </Section>
      <Section title={copy.looks.ruled}>
        <NodeEditor label={n.label} nodes={NODES.slice(0, 3)} ports={PORTS} labels={LABELS} variant="ruled" />
      </Section>
    </View>
  );
}
