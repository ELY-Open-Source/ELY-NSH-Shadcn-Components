import { signal, Text, View } from "nsh";
import { Slider } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy, fill } from "../copy/numeric";
import { Section } from "../section";

const BAND = { min: 20, max: 2000, step: 10 };

/** 0051 Slider: a ruled rail with a tagged thumb and a stepped look; RangeSlider (0052) and VerticalSlider (0053) are its variants. */
export function Demo() {
  const band = signal([20, 350]);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6 w-80">
          <Slider label={copy.slider.label} value={[72]} format={copy.slider.value} />
          <Slider label={copy.slider.label} value={[4]} range={{ min: 0, max: 7, step: 1 }} variant="steps" />
          <View class="gap-2">
            <Slider label={copy.range.label} value={band()} range={BAND} thumbs={[copy.range.low, copy.range.high]} variant="range" onChange={({ value }) => band.set(value)} />
            <Text class="font-mono text-xs text-foreground">{fill(copy.range.value, { low: band()[0], high: band()[1] })}</Text>
          </View>
          <Slider label={copy.vslider.label} value={[-6]} range={{ min: -60, max: 12, step: 1 }} format={copy.vslider.value} variant="vertical" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6 w-80">
          <Slider label={copy.slider.label} value={[40]} format={copy.slider.value} size="small" />
          <Slider label={copy.slider.label} value={[40]} format={copy.slider.value} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <HStack>
          <View class="w-80">
            <Slider label={copy.slider.label} value={[72]} format={copy.slider.value} disabled />
          </View>
        </HStack>
      </Section>
    </View>
  );
}
