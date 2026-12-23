import { signal, Text, View } from "nsh";
import { IconPicker } from "ely/shadcn";
import { copy, fill } from "../copy/selection";
import { Section } from "../section";

const NAMES = copy.picker.names.split(" | ");

/** 0040 IconPicker: filter the glyph tiles, then pick one. */
export function Demo() {
  const chosen = signal(0);
  return (
    <View class="gap-6 w-80">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <IconPicker label={copy.picker.label} names={NAMES} search={copy.picker.search} empty={copy.picker.empty} value={chosen()} onChange={({ index }) => chosen.set(index)} />
          <Text class="font-mono text-xs text-foreground">{fill(copy.picker.value, { name: NAMES[chosen()] })}</Text>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <IconPicker label={copy.picker.label} names={NAMES} search={copy.picker.search} empty={copy.picker.empty} size="small" />
          <IconPicker label={copy.picker.label} names={NAMES} search={copy.picker.search} empty={copy.picker.empty} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <IconPicker label={copy.picker.label} names={NAMES} search={copy.picker.search} empty={copy.picker.empty} value={8} disabled />
      </Section>
    </View>
  );
}
