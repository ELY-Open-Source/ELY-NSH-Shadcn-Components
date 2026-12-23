import { View } from "nsh";
import { SankeyChart } from "ely/shadcn";
import { copy } from "../copy/charts";
import { Section } from "../section";

const NODES = copy.sankey.nodes.split(" | ");
/** `[from, to, requests]`, the nodes by index. */
const LINKS = [
  [0, 3, 620],
  [1, 3, 240],
  [2, 3, 140],
  [3, 4, 610],
  [3, 5, 260],
  [3, 6, 130],
];

/** 0226 SankeyChart: point at a node to follow what passes through it. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sankey.flow}>
        <View class="w-full max-w-xl">
          <SankeyChart label={copy.sankey.traffic} nodes={NODES} links={LINKS} unit="req/s" />
        </View>
      </Section>
      <Section title={copy.sankey.outline}>
        <View class="w-full max-w-xl">
          <SankeyChart label={copy.sankey.traffic} nodes={NODES} links={LINKS} unit="req/s" variant="outline" />
        </View>
      </Section>
    </View>
  );
}
