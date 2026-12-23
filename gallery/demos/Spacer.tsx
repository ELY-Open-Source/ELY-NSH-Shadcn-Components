import { View } from "nsh";
import { Spacer, Stack, Tag } from "ely/shadcn";
import { copy } from "../copy/layout";
import { Section } from "../section";

/** 0102 Spacer: it pushes the two tags to the row's ends; the dimension look draws the room it takes. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <View class="flex-row items-center">
            <Tag label={copy.spacer.start} variant="primary" />
            <Spacer />
            <Tag label={copy.spacer.end} />
          </View>
          <View class="flex-row items-center">
            <Tag label={copy.spacer.start} variant="primary" />
            <Spacer variant="dimension" />
            <Tag label={copy.spacer.end} />
          </View>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <Stack variant="row">
          <Tag label={copy.spacer.start} />
          <Spacer variant="dimension" size="small" />
          <Tag label={copy.spacer.end} />
          <Spacer variant="dimension" size="large" />
          <Tag label={copy.spacer.start} />
        </Stack>
      </Section>
    </View>
  );
}
