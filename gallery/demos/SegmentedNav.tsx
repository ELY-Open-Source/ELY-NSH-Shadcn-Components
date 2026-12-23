import { signal, View } from "nsh";
import { SegmentedNav } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const ITEMS = copy.segnav.items.split(" | ");
const COUNTS = ["128", "112", "3", "13"];

/** 0176 SegmentedNav: a list of deployments by status, on a track or without one. */
export function Demo() {
  const at = signal(0);
  const nav = (variant?: "ghost", size?: "small" | "large") => (
    <SegmentedNav label={copy.segnav.label} items={ITEMS} counts={COUNTS} current={at()} variant={variant} size={size} onChange={({ index }) => at.set(index)} />
  );
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          {nav()}
          {nav("ghost")}
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          {nav(undefined, "small")}
          {nav()}
          {nav(undefined, "large")}
        </View>
      </Section>
    </View>
  );
}
