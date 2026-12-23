import { View } from "nsh";
import { SegmentedControl } from "ely/shadcn";
import { copy } from "../copy/selection";
import { Section } from "../section";

const RANGES = copy.segment.items.split(" | ");
const LAYOUTS = copy.segment.views.split(" | ");

/** 0033 SegmentedControl: a thumb moves under the chosen segment. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-x-12 gap-y-6">
          <SegmentedControl label={copy.segment.label} items={RANGES} value={1} />
          <SegmentedControl label={copy.segment.views_label} items={LAYOUTS} variant="outline" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-end gap-x-12 gap-y-6">
          <SegmentedControl label={copy.size.small} items={LAYOUTS} size="small" />
          <SegmentedControl label={copy.size.default} items={LAYOUTS} />
          <SegmentedControl label={copy.size.large} items={LAYOUTS} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <SegmentedControl label={copy.segment.label} items={RANGES} value={1} disabled />
      </Section>
    </View>
  );
}
