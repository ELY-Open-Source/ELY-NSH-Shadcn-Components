import { View } from "nsh";
import { TreeSelect } from "ely/shadcn";
import { copy } from "../copy/selection";
import { Section } from "../section";

const LEAVES = copy.tree.leaves.split(" | ");
const TREE = copy.tree.roots.split(" | ").map((root) => ({
  id: root,
  label: root,
  children: LEAVES.map((leaf) => {
    const label = leaf.replace("{root}", root);
    return { id: label, label };
  }),
}));

/** 0037 TreeSelect: folders fold open in the drop-down; a leaf is the value. */
export function Demo() {
  return (
    <View class="gap-6 w-80">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <TreeSelect label={copy.tree.label} items={TREE} placeholder={copy.tree.placeholder} />
          <TreeSelect label={copy.tree.label} items={TREE} value={TREE[1].children[2].id} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <TreeSelect label={copy.tree.label} items={TREE} placeholder={copy.tree.placeholder} size="small" />
          <TreeSelect label={copy.tree.label} items={TREE} placeholder={copy.tree.placeholder} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <TreeSelect label={copy.tree.label} items={TREE} value={TREE[0].children[0].id} disabled />
      </Section>
    </View>
  );
}
