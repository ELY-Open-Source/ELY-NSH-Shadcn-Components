import { signal, View } from "nsh";
import { Checkbox } from "ely/shadcn";
import { copy } from "../copy/switches";
import { Section } from "../section";

/** 0041 Checkbox: the box fills and pops its check; left off, it shows the error. */
export function Demo() {
  const armed = signal(false);
  return (
    <View class="gap-6 w-80">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <Checkbox label={copy.check.label} hint={copy.check.hint} checked={armed()} onChange={({ value }) => armed.set(value)} />
          <Checkbox label={copy.check.label} error={armed() ? "" : copy.check.error} checked={armed()} onChange={({ value }) => armed.set(value)} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <Checkbox label={copy.check.label} checked size="small" />
          <Checkbox label={copy.check.label} checked size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="gap-4">
          <Checkbox label={copy.check.label} checked disabled />
          <Checkbox label={copy.check.label} disabled />
        </View>
      </Section>
    </View>
  );
}
