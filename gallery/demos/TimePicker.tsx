import { View } from "nsh";
import { TimePicker } from "ely/shadcn";
import { copy } from "../copy/datetime";
import { Section } from "../section";

/** 0202 TimePicker: press a segment, then type or step it with the arrows. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-6">
          <View class="w-48">
            <TimePicker label={copy.timepicker.label} value="02:30" />
          </View>
          <View class="w-48">
            <TimePicker label={copy.timepicker.period_label} value="18:05" variant="period" />
          </View>
          <View class="w-48">
            <TimePicker label={copy.timepicker.seconds_label} value="10:24:15" />
          </View>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-end gap-6">
          <View class="w-48">
            <TimePicker label={copy.size.small} value="09:30" size="small" />
          </View>
          <View class="w-48">
            <TimePicker label={copy.size.default} value="09:30" />
          </View>
          <View class="w-48">
            <TimePicker label={copy.size.large} value="09:30" size="large" />
          </View>
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="w-48">
          <TimePicker label={copy.timepicker.label} value="02:30" disabled />
        </View>
      </Section>
    </View>
  );
}
