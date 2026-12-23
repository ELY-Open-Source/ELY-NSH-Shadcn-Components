import { View } from "nsh";
import { Slider } from "ely/shadcn";
import { copy } from "../copy/numeric";
import { Section } from "../section";

const LIMITS = copy.vslider.items.split(" | ");
const LEVELS = [72, 48, 24];

/** 0051 Slider, with 0052 RangeSlider and 0053 VerticalSlider as its variants. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-sm gap-8">
          <Slider label={copy.slider.label} value={[72]} format={copy.slider.value} />
          <Slider
            label={copy.range.label}
            value={[512, 2048]}
            range={{ min: 128, max: 3072, step: 128 }}
            format={copy.range.value}
            thumbs={[copy.range.low, copy.range.high]}
            variant="range"
          />
          <Slider label={copy.steps.label} value={[3]} range={{ min: 1, max: 8, step: 1 }} variant="steps" />
          <View class="flex-row gap-12">
            {LIMITS.map((name, i) => (
              <Slider label={name} value={[LEVELS[i]]} format={copy.vslider.value} variant="vertical" />
            ))}
          </View>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="w-full max-w-sm gap-6">
          <Slider label={copy.size.small} value={[40]} size="small" />
          <Slider label={copy.size.default} value={[40]} />
          <Slider label={copy.size.large} value={[40]} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="w-full max-w-sm">
          <Slider label={copy.slider.label} value={[72]} format={copy.slider.value} disabled />
        </View>
      </Section>
    </View>
  );
}
