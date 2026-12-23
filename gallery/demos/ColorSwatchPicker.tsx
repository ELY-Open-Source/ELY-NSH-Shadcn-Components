import { signal, Text, View } from "nsh";
import { ColorSwatchPicker } from "ely/shadcn";
import { copy, fill } from "../copy/selection";
import { Section } from "../section";

const NAMES = copy.swatch.names.split(" | ");

/** 0039 ColorSwatchPicker: the theme's colors as chips; they follow theme switches. */
export function Demo() {
  const chosen = signal(2);
  return (
    <View class="gap-6 w-80">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <ColorSwatchPicker label={copy.swatch.label} names={NAMES} value={chosen()} onChange={({ index }) => chosen.set(index)} />
          <Text class="font-mono text-xs text-foreground">{fill(copy.swatch.value, { name: NAMES[chosen()] })}</Text>
          <ColorSwatchPicker label={copy.swatch.label} names={NAMES} value={4} variant="strip" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <ColorSwatchPicker label={copy.swatch.label} names={NAMES} size="small" />
          <ColorSwatchPicker label={copy.swatch.label} names={NAMES} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <ColorSwatchPicker label={copy.swatch.label} names={NAMES} value={1} disabled />
      </Section>
    </View>
  );
}
