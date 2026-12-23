import { View } from "nsh";
import { Spinner } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/feedback";
import { Section } from "../section";

/** 0076 Spinner: blocks light clockwise, bars rise in turn, dots scan. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <HStack>
          <Spinner label={copy.spinner.label} />
          <Spinner label={copy.spinner.label} variant="bars" />
          <Spinner label={copy.spinner.label} variant="dots" />
        </HStack>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <Spinner label={copy.spinner.label} size="small" />
          <Spinner label={copy.spinner.label} size="large" />
        </HStack>
      </Section>
    </View>
  );
}
