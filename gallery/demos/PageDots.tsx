import { signal, Text, View } from "nsh";
import { PageDots } from "ely/shadcn";
import { copy } from "../copy/links";
import { Section } from "../section";

const SLIDES = copy.dots.items.split(" | ");

/** 0119 PageDots: the vermilion carriage slides to the pressed dot; the bars fill as the set advances. */
export function Demo() {
  const at = signal(0);
  const dots = (variant?: "bars", size?: "small" | "large") => (
    <PageDots total={SLIDES.length} value={at()} label={copy.dots.label} itemLabel={copy.dots.item_a11y} variant={variant} size={size} onChange={({ index }) => at.set(index)} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4 items-start">
          <View class="w-72 h-24 border border-foreground items-center justify-center">
            <Text class="font-mono text-sm text-foreground">{SLIDES[at()]}</Text>
          </View>
          {dots()}
          {dots("bars")}
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4 items-start">
          {dots(undefined, "small")}
          {dots(undefined, "large")}
        </View>
      </Section>
    </View>
  );
}
