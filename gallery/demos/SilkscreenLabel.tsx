import { View } from "nsh";
import { SilkscreenLabel } from "ely/shadcn";
import { copy } from "../copy/panels";
import { Section } from "../section";

const LEGENDS = copy.silk.legends.split(" | ");

/** 0358 SilkscreenLabel: the lines draw in from the left as the words fade in. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="max-w-xs gap-6">
          <SilkscreenLabel text={LEGENDS[0]} />
          <SilkscreenLabel text={LEGENDS[1]} variant="bracket" />
          <SilkscreenLabel text={LEGENDS[2]} variant="arrow" />
          <SilkscreenLabel text={LEGENDS[3]} variant="boxed" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="max-w-xs gap-6">
          <SilkscreenLabel text={LEGENDS[4]} size="small" />
          <SilkscreenLabel text={LEGENDS[4]} />
          <SilkscreenLabel text={LEGENDS[4]} size="large" />
        </View>
      </Section>
    </View>
  );
}
