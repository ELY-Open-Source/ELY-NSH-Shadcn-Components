import { View } from "nsh";
import { DatePicker } from "ely/shadcn";
import { copy } from "../copy/datetime";
import { Section } from "../section";

const WEEKDAYS = copy.calendar.weekdays.split(" | ");
const MONTHS = copy.calendar.months.split(" | ");
const KEYS = [copy.calendar.prev_a11y, copy.calendar.next_a11y, copy.datepicker.clear_a11y, copy.datepicker.time];
const pad = (n: number) => String(n).padStart(2, "0");
const iso = (d: Date) => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
const shift = (days: number) => new Date(Date.now() + days * 86_400_000);

/** 0200 DatePicker: the month drops from the box; DateRangePicker (0201) bands a range, DateTimePicker (0203) sets a time under it. */
export function Demo() {
  const picker = (label: string, value: string, variant?: "range" | "time", size?: "small" | "large", disabled?: boolean) => (
    <DatePicker label={label} value={value} keys={KEYS} weekdays={WEEKDAYS} months={MONTHS} variant={variant} size={size} disabled={disabled} />
  );
  return (
    <View class="gap-6 w-80">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          {picker(copy.datepicker.label, iso(shift(0)))}
          {picker(copy.datepicker.range_label, `${iso(shift(1))}/${iso(shift(6))}`, "range")}
          {picker(copy.datepicker.time_label, `${iso(shift(2))}T09:30`, "time")}
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          {picker(copy.datepicker.label, "", undefined, "small")}
          {picker(copy.datepicker.label, "", undefined, "large")}
        </View>
      </Section>
      <Section title={copy.sections.states}>{picker(copy.datepicker.label, iso(shift(0)), undefined, undefined, true)}</Section>
    </View>
  );
}
