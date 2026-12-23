import { View } from "nsh";
import { TreeSelect, type TreeSelectProps } from "ely/shadcn";
import { copy } from "../copy/selection";
import { Section } from "../section";

const folder = (id: string, names: string[]) => ({ id, label: id, children: names.map((name) => ({ id: `${id}/${name}`, label: name })) });
const FOLDERS = [folder("apps", ["web", "docs", "admin"]), folder("packages", ["ui", "config", "tsconfig"]), { id: "examples", label: "examples" }];

/** 0037 TreeSelect: folders fold open in the list; a leaf is the value. */
export function Demo() {
  const root = (props?: Partial<TreeSelectProps>) => <TreeSelect label={copy.tree.label} items={FOLDERS} placeholder={copy.tree.placeholder} {...props} />;
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-6">
          <View class="w-full max-w-xs">{root({ value: "apps/web" })}</View>
          <View class="w-full max-w-xs">{root()}</View>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-end gap-6">
          <View class="w-48">{root({ label: copy.size.small, size: "small" })}</View>
          <View class="w-48">{root({ label: copy.size.default })}</View>
          <View class="w-48">{root({ label: copy.size.large, size: "large" })}</View>
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="w-full max-w-xs">{root({ value: "packages/ui", disabled: true })}</View>
      </Section>
    </View>
  );
}
