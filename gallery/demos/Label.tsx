import { View } from "nsh";
import { Label } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/typography";
import { Section } from "../section";

/** 0061 Label: a field label with its unit; the required mark scales in when the tag is set. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <HStack>
          <Label text={copy.label.text} note={copy.label.note} />
          <Label text={copy.label.text} note={copy.label.note} required={copy.label.required} />
        </HStack>
      </Section>
      <Section title={copy.sections.states}>
        <Label text={copy.label.text} note={copy.label.note} required={copy.label.required} disabled />
      </Section>
    </View>
  );
}
