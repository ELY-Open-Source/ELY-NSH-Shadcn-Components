import { View } from "nsh";
import { SankeyChart } from "ely/shadcn";
import { copy } from "../copy/charts";
import { Section } from "../section";

const NODES = copy.sankey.nodes.split(" | ");
const LINKS = [[0, 3, 16], [1, 3, 8], [2, 4, 8], [3, 4, 24], [4, 5, 22], [4, 6, 10]];

/** 0226 SankeyChart: ribbons sweep in from the inputs; the pointer or a node chip dims the flows that miss the node. Ruled outlines the ribbons. */
export function Demo() {
  return (
    <View class="gap-6 w-full max-w-96">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <SankeyChart label={copy.sankey.label} nodes={NODES} links={LINKS} />
          <SankeyChart label={copy.sankey.label} nodes={NODES} links={LINKS} variant="ruled" />
        </View>
      </Section>
    </View>
  );
}
