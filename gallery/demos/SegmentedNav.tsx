import { signal, View } from "nsh";
import { SegmentedNav } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const ITEMS = copy.segnav.items.split(" | ");
const COUNTS = copy.segnav.counts.split(" | ");

/** 0176 SegmentedNav: the vermilion bar slides to the chosen view; its counter flips up. */
export function Demo() {
  const at = signal(0);
  const nav = (variant?: "open", size?: "small" | "large") => (
    <SegmentedNav label={copy.segnav.label} items={ITEMS} counts={COUNTS} current={at()} variant={variant} size={size} onChange={({ index }) => at.set(index)} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          {nav()}
          {nav("open")}
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          {nav(undefined, "small")}
          {nav(undefined, "large")}
        </View>
      </Section>
    </View>
  );
}
