import { View } from "nsh";
import { ChipSelect } from "ely/shadcn";
import { copy } from "../copy/selection";
import { Section } from "../section";

const STATUSES = copy.chip.items.split(" | ");
const CHOSEN = [STATUSES[0], STATUSES[1]];

/** 0034 ChipSelect: filters that turn on and off on their own. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <ChipSelect label={copy.chip.label} items={STATUSES} value={CHOSEN} />
          <ChipSelect label={copy.chip.label} items={STATUSES} value={CHOSEN} variant="solid" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <ChipSelect label={copy.size.small} items={STATUSES} value={CHOSEN} size="small" />
          <ChipSelect label={copy.size.default} items={STATUSES} value={CHOSEN} />
          <ChipSelect label={copy.size.large} items={STATUSES} value={CHOSEN} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <ChipSelect label={copy.chip.label} items={STATUSES} value={CHOSEN} disabled />
      </Section>
    </View>
  );
}
