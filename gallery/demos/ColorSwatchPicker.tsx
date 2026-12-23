import { View } from "nsh";
import { ColorSwatchPicker } from "ely/shadcn";
import { copy } from "../copy/selection";
import { Section } from "../section";

const NAMES = copy.swatch.names.split(" | ");

/** 0039 ColorSwatchPicker: the theme's colors, which follow a switch of the theme. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <ColorSwatchPicker label={copy.swatch.label} names={NAMES} value={7} />
          <ColorSwatchPicker label={copy.swatch.label} names={NAMES} value={7} variant="strip" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <ColorSwatchPicker label={copy.size.small} names={NAMES} value={5} size="small" />
          <ColorSwatchPicker label={copy.size.default} names={NAMES} value={5} />
          <ColorSwatchPicker label={copy.size.large} names={NAMES} value={5} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <ColorSwatchPicker label={copy.swatch.label} names={NAMES} value={2} disabled />
      </Section>
    </View>
  );
}
