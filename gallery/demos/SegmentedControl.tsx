import { View } from "nsh";
import { SegmentedControl } from "ely/shadcn";
import { copy } from "../copy/selection";
import { Section } from "../section";

const ZOOM = copy.segment.items.split(" | ");
const VIEWS = copy.segment.views.split(" | ");

/** 0033 SegmentedControl: the ink block slides and stretches to the chosen segment. */
export function Demo() {
  return (
    <View class="gap-6 w-80">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <SegmentedControl label={copy.segment.label} items={ZOOM} value={1} />
          <SegmentedControl label={copy.segment.views_label} items={VIEWS} variant="default" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <SegmentedControl label={copy.segment.label} items={ZOOM} size="small" />
          <SegmentedControl label={copy.segment.label} items={ZOOM} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <SegmentedControl label={copy.segment.label} items={ZOOM} value={2} disabled />
      </Section>
    </View>
  );
}
