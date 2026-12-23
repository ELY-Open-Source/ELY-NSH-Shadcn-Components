import { signal, Text, View } from "nsh";
import { AgendaView } from "ely/shadcn";
import { copy, fill } from "../copy/datetime";
import { Section } from "../section";

const WEEKDAYS = copy.calendar.weekdays.split(" | ");
const MONTHS = copy.calendar.months.split(" | ");
const NAMES = copy.agenda.events.split(" | ").map((event) => event.split(" / "));
const SLOTS: [number, string, string][] = [[0, "09:00", "10:30"], [0, "14:00", "18:00"], [1, "10:00", "12:00"], [1, "16:00", "16:30"], [3, "11:00", "13:00"], [3, "17:00", "18:00"]];
const pad = (n: number) => String(n).padStart(2, "0");
const iso = (d: Date) => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
const EVENTS = SLOTS.map(([day, from, to], i) => [iso(new Date(Date.now() + day * 86_400_000)), from, to, NAMES[i][0], NAMES[i][1]]);

/** 0208 AgendaView: rows slide in one after another; today's lamp breathes beside its tag. */
export function Demo() {
  const opened = signal("");
  const agenda = (events: string[][], variant?: "compact") => (
    <AgendaView label={copy.agenda.label} events={events} weekdays={WEEKDAYS} months={MONTHS} today={copy.agenda.today} empty={copy.agenda.empty} variant={variant} onSelect={({ index }) => opened.set(events[index][3])} />
  );
  return (
    <View class="gap-6 w-full max-w-96">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          {agenda(EVENTS)}
          <Text class="font-mono text-xs text-foreground">{fill(copy.agenda.picked, { title: opened() })}</Text>
          {agenda(EVENTS, "compact")}
        </View>
      </Section>
      <Section title={copy.sections.states}>{agenda([])}</Section>
    </View>
  );
}
