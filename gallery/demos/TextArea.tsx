import { View } from "nsh";
import { TextArea } from "ely/shadcn";
import { copy } from "../copy/inputs";
import { Section } from "../section";

/** 0014 TextArea, with 0026 AutoGrowInput as its grow variant. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-md gap-6">
          <TextArea label={copy.area.label} placeholder={copy.area.placeholder} hint={copy.area.hint} max={500} />
          <TextArea label={copy.grow.label} placeholder={copy.grow.placeholder} variant="grow" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="w-full max-w-md gap-6">
          <TextArea label={copy.area.label} placeholder={copy.area.placeholder} hint={copy.area.error} invalid />
          <TextArea label={copy.area.label} value={copy.area.sample} disabled />
        </View>
      </Section>
    </View>
  );
}
