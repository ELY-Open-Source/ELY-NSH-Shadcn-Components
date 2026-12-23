import { View } from "nsh";
import { TreeTable } from "ely/shadcn";
import { copy } from "../copy/data";
import { Section } from "../section";

const COLUMNS = copy.treetable.columns.split(" | ");
const ROWS = copy.treetable.rows.split(" | ").map((row) => row.split(" / "));
const NODES = copy.treeview.nodes.split(" | ").map((node) => node.split(" / "));

/** 0144 TreeTable: parents fold their children; the outline is the 0150 Tree. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <TreeTable label={copy.treetable.label} columns={COLUMNS} rows={ROWS.map((row) => row.slice(1))} depths={ROWS.map((row) => Number(row[0]))} />
          <TreeTable label={copy.treeview.label} rows={NODES.map((node) => [node[1]])} depths={NODES.map((node) => Number(node[0]))} variant="outline" />
        </View>
      </Section>
    </View>
  );
}
