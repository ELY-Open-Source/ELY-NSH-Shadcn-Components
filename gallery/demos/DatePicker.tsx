import { View } from "nsh";
import { DatePicker, type DatePickerProps } from "ely/shadcn";
import { copy } from "../copy/datetime";
import { Section } from "../section";

const WEEKDAYS = copy.calendar.weekdays.split(" | ");
const MONTHS = copy.calendar.months_short.split(" | ");
const WORDS = [copy.calendar.prev_a11y, copy.calendar.next_a11y, copy.datepicker.clear_a11y, copy.datepicker.time];
const TODAY = new Date();
const on = (day: number) => `${TODAY.getFullYear()}-${String(TODAY.getMonth() + 1).padStart(2, "0")}-${String(day).padStart(2, "0")}`;

/** 0200 DatePicker, with 0201 DateRangePicker and 0203 DateTimePicker as its variants. */
export function Demo() {
  const picker = (props?: Partial<DatePickerProps>) => (
    <DatePicker label={copy.datepicker.label} words={[...WORDS, copy.datepicker.placeholder]} weekdays={WEEKDAYS} months={MONTHS} {...props} />
  );
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-6">
          <View class="w-full max-w-xs">{picker({ value: on(16) })}</View>
          <View class="w-full max-w-xs">{picker({ label: copy.datepicker.range_label, value: `${on(8)}/${on(18)}`, variant: "range" })}</View>
          <View class="w-full max-w-xs">{picker({ label: copy.datepicker.time_label, value: `${on(16)}T09:30`, variant: "time" })}</View>
          <View class="w-full max-w-xs">{picker({ label: copy.datepicker.range_label, variant: "range", words: [...WORDS, copy.datepicker.range_placeholder] })}</View>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-end gap-6">
          <View class="w-48">{picker({ label: copy.size.small, size: "small" })}</View>
          <View class="w-48">{picker({ label: copy.size.default })}</View>
          <View class="w-48">{picker({ label: copy.size.large, size: "large" })}</View>
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="w-full max-w-xs">{picker({ value: on(16), disabled: true })}</View>
      </Section>
    </View>
  );
}
