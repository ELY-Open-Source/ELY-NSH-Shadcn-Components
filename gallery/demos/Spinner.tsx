import { Text, View } from "nsh";
import { Spinner } from "ely/shadcn";
import { copy } from "../copy/feedback";
import { Section } from "../section";

/** 0076 Spinner: beside the words for what is under way, or on its own. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <View class="flex-row items-center gap-2">
            <Spinner label={copy.spinner.building} size="small" />
            <Text class="text-sm text-foreground">{copy.spinner.building}</Text>
          </View>
          <View class="flex-row items-center gap-8">
            <Spinner label={copy.spinner.label} />
            <Spinner label={copy.spinner.label} variant="bars" />
            <Spinner label={copy.spinner.label} variant="dots" />
          </View>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row items-center gap-8">
          <Spinner label={copy.spinner.label} size="small" />
          <Spinner label={copy.spinner.label} />
          <Spinner label={copy.spinner.label} size="large" />
        </View>
      </Section>
    </View>
  );
}
