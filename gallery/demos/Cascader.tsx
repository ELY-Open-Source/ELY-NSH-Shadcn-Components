import { View } from "nsh";
import { Cascader } from "ely/shadcn";
import { copy } from "../copy/selection";
import { Section } from "../section";

const SITES = copy.cascader.sites.split(" | ");
const RACKS = copy.cascader.racks.split(" | ");
const UNITS = copy.cascader.units.split(" | ");
const TREE = SITES.map((site, s) => ({
  id: site,
  label: site,
  children: RACKS.slice(s * 3, s * 3 + 3).map((rack) => ({
    id: `${site}/${rack}`,
    label: rack,
    children: UNITS.map((unit) => ({ id: `${site}/${rack}/${unit}`, label: unit })),
  })),
}));
const PATH = [TREE[0].id, TREE[0].children[1].id, TREE[0].children[1].children[2].id];

/** 0036 Cascader: site, rack, unit — each column slides in beside the last; touch screens step one column at a time. */
export function Demo() {
  const props = { label: copy.cascader.label, items: TREE, placeholder: copy.cascader.placeholder, back: copy.cascader.back, separator: copy.cascader.separator };
  return (
    <View class="gap-6 w-80">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <Cascader {...props} />
          <Cascader {...props} value={PATH} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <Cascader {...props} size="small" />
          <Cascader {...props} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <Cascader {...props} value={PATH} disabled />
      </Section>
    </View>
  );
}
