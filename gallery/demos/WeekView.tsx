import { View } from "nsh";
import { WeekView } from "ely/shadcn";
import { copy } from "../copy/datetime";
import { Section } from "../section";

const WEEKDAYS = copy.calendar.weekdays.split(" | ");
const NAMES = copy.weekview.events.split(" | ").map((event) => event.split(" / "));
// The day from the start of the week, from, to and the chart color of each event.
const TIMES = [
  ["1", "09:00", "10:00", "1"],
  ["1", "13:00", "14:30", "2"],
  ["2", "11:00", "11:30", "1"],
  ["3", "09:30", "11:30", "4"],
  ["3", "13:00", "14:00", "5"],
  ["4", "10:00", "11:30", "5"],
  ["5", "09:00", "09:30", "1"],
  ["5", "14:00", "15:00", "2"],
];
const EVENTS = TIMES.map(([day, from, to, color], i) => [day, from, to, ...NAMES[i], color]);
const DAY = [
  ["0", "09:00", "10:00", ...NAMES[0], "1"],
  ["0", "10:30", "12:30", ...NAMES[3], "4"],
  ["0", "11:00", "12:00", ...NAMES[4], "5"],
  ["0", "14:00", "15:00", ...NAMES[7], "2"],
];
const TODAY = new Date();
const SUNDAY = new Date(TODAY.getFullYear(), TODAY.getMonth(), TODAY.getDate() - TODAY.getDay());
const START = `${SUNDAY.getFullYear()}-${String(SUNDAY.getMonth() + 1).padStart(2, "0")}-${String(SUNDAY.getDate()).padStart(2, "0")}`;

/** 0206 WeekView, with 0207 DayView as its day variant. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-8">
          <WeekView label={copy.weekview.label} start={START} events={EVENTS} weekdays={WEEKDAYS} now={copy.weekview.now_a11y} />
          <View class="w-full max-w-sm">
            <WeekView label={copy.weekview.day_label} events={DAY} weekdays={WEEKDAYS} now={copy.weekview.now_a11y} variant="day" />
          </View>
        </View>
      </Section>
    </View>
  );
}
