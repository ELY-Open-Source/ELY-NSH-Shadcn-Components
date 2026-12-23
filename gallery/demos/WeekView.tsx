import { signal, Text, View } from "nsh";
import { WeekView } from "ely/shadcn";
import { copy, fill } from "../copy/datetime";
import { Section } from "../section";

const WEEKDAYS = copy.calendar.weekdays.split(" | ");
const NAMES = copy.weekview.events.split(" | ").map((event) => event.split(" / "));
const SLOTS = [["0", "09:00", "12:00"], ["1", "10:30", "12:00"], ["2", "13:00", "16:30"], ["3", "08:00", "09:00"], ["4", "14:00", "17:00"], ["5", "11:00", "12:30"]];
const EVENTS = SLOTS.map((slot, i) => [...slot, NAMES[i][0], NAMES[i][1]]);
const pad = (n: number) => String(n).padStart(2, "0");
const iso = (d: Date) => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
const SUNDAY = new Date(Date.now() - new Date().getDay() * 86_400_000);

/** 0206 WeekView: blocks grow down from their start one after another; the vermilion line marks now; DayView (0207) shows one day. */
export function Demo() {
  const opened = signal("");
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <WeekView label={copy.weekview.label} start={iso(SUNDAY)} events={EVENTS} weekdays={WEEKDAYS} now={copy.weekview.now_a11y} onSelect={({ index }) => opened.set(EVENTS[index][3])} />
          <Text class="font-mono text-xs text-foreground">{fill(copy.weekview.picked, { title: opened() })}</Text>
          <View class="w-80">
            <WeekView label={copy.weekview.day_label} events={EVENTS.map((event) => ["0", ...event.slice(1)])} weekdays={WEEKDAYS} now={copy.weekview.now_a11y} variant="day" />
          </View>
        </View>
      </Section>
    </View>
  );
}
