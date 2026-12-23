import { signal, Text, View } from "nsh";
import { ChipSelect } from "ely/shadcn";
import { copy, fill } from "../copy/selection";
import { Section } from "../section";

const TYPES = copy.chip.items.split(" | ");
const START = [TYPES[0], TYPES[1]];

/** 0034 ChipSelect: chips latch with a check; the count follows. */
export function Demo() {
  const picked = signal(START.length);
  return (
    <View class="gap-6 w-80">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <ChipSelect label={copy.chip.label} items={TYPES} value={START} onChange={({ value }) => picked.set(value.length)} />
          <Text class="font-mono text-xs text-foreground">{fill(copy.chip.count, { n: picked(), total: TYPES.length })}</Text>
          <ChipSelect label={copy.chip.label} items={TYPES} value={START} variant="accent" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <ChipSelect label={copy.chip.label} items={TYPES} value={START} size="small" />
          <ChipSelect label={copy.chip.label} items={TYPES} value={START} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <ChipSelect label={copy.chip.label} items={TYPES} value={START} disabled />
      </Section>
    </View>
  );
}
