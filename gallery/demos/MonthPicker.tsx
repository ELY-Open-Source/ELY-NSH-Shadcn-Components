import { View } from "nsh";
import { MonthPicker } from "ely/shadcn";
import { copy } from "../copy/datetime";
import { Section } from "../section";

const MONTHS = copy.calendar.months.split(" | ");

/** 0204 MonthPicker: the ink carriage slides to each pick; YearPicker (0205) pages twelve years at a time. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-6">
          <View class="w-80">
            <MonthPicker label={copy.monthpicker.label} months={MONTHS} controls={[copy.monthpicker.prev_a11y, copy.monthpicker.next_a11y]} />
          </View>
          <View class="w-80">
            <MonthPicker label={copy.monthpicker.year_label} controls={[copy.monthpicker.prev_page_a11y, copy.monthpicker.next_page_a11y]} variant="year" />
          </View>
        </View>
      </Section>
    </View>
  );
}
