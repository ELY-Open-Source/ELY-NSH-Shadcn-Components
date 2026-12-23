import { View } from "nsh";
import { MonthPicker } from "ely/shadcn";
import { copy } from "../copy/datetime";
import { Section } from "../section";

const MONTHS = copy.calendar.months_short.split(" | ");
const YEAR = new Date().getFullYear();

/** 0204 MonthPicker, with 0205 YearPicker as its year variant. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap items-start gap-8">
          <MonthPicker label={copy.monthpicker.label} value={`${YEAR}-08`} months={MONTHS} controls={[copy.monthpicker.prev_a11y, copy.monthpicker.next_a11y]} />
          <MonthPicker label={copy.monthpicker.year_label} value={String(YEAR - 2)} controls={[copy.monthpicker.prev_page_a11y, copy.monthpicker.next_page_a11y]} variant="year" />
        </View>
      </Section>
    </View>
  );
}
