import { signal, Text, View } from "nsh";
import { PageDots } from "ely/shadcn";
import { copy } from "../copy/links";
import { Section } from "../section";

const TITLES = copy.dots.items.split(" | ");
const BODIES = copy.dots.bodies.split(" | ");

/** 0119 PageDots: which slide shows, and a press away from any other. */
export function Demo() {
  const at = signal(1);
  const dots = (variant?: "bars", size?: "small" | "large") => (
    <PageDots total={TITLES.length} value={at()} label={copy.dots.label} itemLabel={copy.dots.item_a11y} variant={variant} size={size} onChange={({ index }) => at.set(index)} />
  );
  const slide = (variant?: "bars") => (
    <View class="w-full max-w-xs gap-6 rounded-xl border border-border p-6">
      <View class="gap-1">
        <Text class="font-semibold text-foreground">{TITLES[at()]}</Text>
        <Text class="h-10 text-sm text-muted-foreground">{BODIES[at()]}</Text>
      </View>
      <View class="items-center">{dots(variant)}</View>
    </View>
  );
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-6">
          {slide()}
          {slide("bars")}
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-center gap-10">
          {dots(undefined, "small")}
          {dots()}
          {dots(undefined, "large")}
        </View>
      </Section>
    </View>
  );
}
