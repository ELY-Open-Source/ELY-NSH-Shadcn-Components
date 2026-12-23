import { signal, View } from "nsh";
import { Checkbox } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/switches";
import { Section } from "../section";

/** 0041 Checkbox: a label and help beside the box; left off where it is needed, it shows the error. */
export function Demo() {
  const accepted = signal(false);
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <Checkbox label={copy.check.approval} hint={copy.check.approval_hint} checked />
          <Checkbox label={copy.check.updates} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack size="large">
          <Checkbox label={copy.size.small} size="small" checked />
          <Checkbox label={copy.size.default} checked />
          <Checkbox label={copy.size.large} size="large" checked />
        </HStack>
      </Section>
      <Section title={copy.sections.states}>
        <View class="gap-4">
          <Checkbox label={copy.check.terms} error={accepted() ? "" : copy.check.error} checked={accepted()} onChange={({ value }) => accepted.set(value)} />
          <Checkbox label={copy.check.approval} checked disabled />
          <Checkbox label={copy.check.updates} disabled />
        </View>
      </Section>
    </View>
  );
}
