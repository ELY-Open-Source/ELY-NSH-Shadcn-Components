import { View } from "nsh";
import { TextArea } from "ely/shadcn";
import { copy } from "../copy/inputs";
import { Section } from "../section";

/** 0014 TextArea with its AutoGrowInput 0026 variant: four ruled lines and a count, or a box that grows with the text. */
export function Demo() {
  return (
    <View class="gap-6 w-80">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <TextArea label={copy.area.label} placeholder={copy.area.placeholder} hint={copy.area.hint} max={500} />
          <TextArea label={copy.grow.label} placeholder={copy.grow.placeholder} variant="grow" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <TextArea label={copy.area.label} value={copy.area.placeholder} disabled />
      </Section>
    </View>
  );
}
