import { View } from "nsh";
import { AgendaView, type AgendaViewProps } from "ely/shadcn";
import { copy } from "../copy/datetime";
import { Section } from "../section";

const WEEKDAYS = copy.calendar.weekdays.split(" | ");
const MONTHS = copy.calendar.months_short.split(" | ");
const NAMES = copy.agenda.events.split(" | ").map((event) => event.split(" / "));
const TODAY = new Date();

/** The ISO date some days from today. */
function ahead(days: number): string {
  const date = new Date(TODAY.getFullYear(), TODAY.getMonth(), TODAY.getDate() + days);
  return `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, "0")}-${String(date.getDate()).padStart(2, "0")}`;
}

// The date, from, to and the chart color of each event.
const TIMES = [
  [ahead(0), "09:30", "09:45", "1"],
  [ahead(0), "14:00", "15:00", "4"],
  [ahead(1), "10:00", "10:30", "2"],
  [ahead(3), "09:00", "09:30", "3"],
  [ahead(3), "11:00", "12:30", "2"],
  [ahead(3), "17:00", "17:30", "5"],
];
const EVENTS = TIMES.map(([date, from, to, color], i) => [date, from, to, ...NAMES[i], color]);

/** 0208 AgendaView: the coming events, a heading for each day. */
export function Demo() {
  const agenda = (props?: Partial<AgendaViewProps>) => (
    <AgendaView label={copy.agenda.label} events={EVENTS} weekdays={WEEKDAYS} months={MONTHS} today={copy.agenda.today} empty={copy.agenda.empty} {...props} />
  );
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-md gap-6">
          {agenda()}
          {agenda({ variant: "compact" })}
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="w-full max-w-md">{agenda({ events: [] })}</View>
      </Section>
    </View>
  );
}
