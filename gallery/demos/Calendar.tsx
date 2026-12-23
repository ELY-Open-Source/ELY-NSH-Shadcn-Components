import { View } from "nsh";
import { Calendar } from "ely/shadcn";
import { copy } from "../copy/datetime";
import { Section } from "../section";

const WEEKDAYS = copy.calendar.weekdays.split(" | ");
const MONTHS = copy.calendar.months.split(" | ");
const CONTROLS = [copy.calendar.prev_a11y, copy.calendar.next_a11y];
const TODAY = new Date();
const on = (day: number) => `${TODAY.getFullYear()}-${String(TODAY.getMonth() + 1).padStart(2, "0")}-${String(day).padStart(2, "0")}`;

/** 0199 Calendar: one day, or a range picked in two presses; the ghost look goes into a card or a popover of your own. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap items-start gap-8">
          <Calendar label={copy.calendar.label} value={on(TODAY.getDate() === 16 ? 17 : 16)} controls={CONTROLS} weekdays={WEEKDAYS} months={MONTHS} />
          <Calendar label={copy.calendar.range_label} value={`${on(8)}/${on(18)}`} controls={CONTROLS} weekdays={WEEKDAYS} months={MONTHS} variant="ghost" />
        </View>
      </Section>
    </View>
  );
}
