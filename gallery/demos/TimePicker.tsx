import { View } from "nsh";
import { TimePicker } from "ely/shadcn";
import { copy } from "../copy/datetime";
import { Section } from "../section";

/** 0202 TimePicker: press a key, then step it with the arrows or type; each changed digit rolls down into place. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <TimePicker label={copy.timepicker.label} value="09:30" />
          <TimePicker label={copy.timepicker.period_label} value="18:05" variant="period" />
          <TimePicker label={copy.timepicker.seconds_label} value="10:24:15" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <TimePicker label={copy.timepicker.label} value="09:30" size="small" />
          <TimePicker label={copy.timepicker.label} value="09:30" size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <TimePicker label={copy.timepicker.label} value="09:30" disabled />
      </Section>
    </View>
  );
}
