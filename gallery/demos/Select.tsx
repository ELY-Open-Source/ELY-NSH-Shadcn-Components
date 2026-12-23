import { View } from "nsh";
import { Select } from "ely/shadcn";
import { copy } from "../copy/selection";
import { Section } from "../section";

const GROUPS = copy.select.groups.split(" | ");
const REGIONS = copy.select.items.split(" | ").map((title, i) => ({ value: title, title, group: GROUPS[i < 3 ? 0 : 1] }));
const ENVIRONMENTS = copy.ghost.items.split(" | ").map((title) => ({ value: title, title }));
const VERSIONS = ["24.x", "22.x", "20.x"].map((title) => ({ value: title, title }));

/** 0027 Select, with 0028 NativeSelect as its native variant. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap items-end gap-6">
          <View class="w-full max-w-xs">
            <Select label={copy.select.label} items={REGIONS} value={REGIONS[0].value} placeholder={copy.select.placeholder} clear={copy.select.clear} />
          </View>
          <View class="w-40">
            <Select label={copy.native.label} items={VERSIONS} value="22.x" variant="native" />
          </View>
          <View class="w-40">
            <Select label={copy.ghost.label} items={ENVIRONMENTS} value={ENVIRONMENTS[0].value} variant="ghost" />
          </View>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-end gap-6">
          <View class="w-48">
            <Select label={copy.size.small} items={REGIONS} placeholder={copy.select.placeholder} size="small" />
          </View>
          <View class="w-48">
            <Select label={copy.size.default} items={REGIONS} placeholder={copy.select.placeholder} />
          </View>
          <View class="w-48">
            <Select label={copy.size.large} items={REGIONS} placeholder={copy.select.placeholder} size="large" />
          </View>
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="w-full max-w-xs">
          <Select label={copy.select.label} items={REGIONS} value={REGIONS[3].value} disabled />
        </View>
      </Section>
    </View>
  );
}
