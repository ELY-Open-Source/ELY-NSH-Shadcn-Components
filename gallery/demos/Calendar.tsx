import { signal, Text, View } from "nsh";
import { Calendar } from "ely/shadcn";
import { copy, fill } from "../copy/datetime";
import { Section } from "../section";

const WEEKDAYS = copy.calendar.weekdays.split(" | ");
const MONTHS = copy.calendar.months.split(" | ");
const CONTROLS = [copy.calendar.prev_a11y, copy.calendar.next_a11y];
const pad = (n: number) => String(n).padStart(2, "0");
const iso = (d: Date) => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
const shift = (days: number) => new Date(Date.now() + days * 86_400_000);

/** 0199 Calendar: a pick fills in ink as the vermilion rule draws across; the plain look takes a range in two presses. */
export function Demo() {
  const picked = signal(iso(shift(0)));
  const range = signal(`${iso(shift(2))}/${iso(shift(5))}`);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-6">
          <View class="w-80 gap-2">
            <Calendar label={copy.calendar.label} value={picked()} controls={CONTROLS} weekdays={WEEKDAYS} months={MONTHS} onChange={({ value }) => picked.set(value)} />
            <Text class="font-mono text-xs text-foreground">{fill(copy.calendar.picked, { date: picked() })}</Text>
          </View>
          <View class="w-80 gap-2">
            <Calendar label={copy.calendar.label} value={range()} controls={CONTROLS} weekdays={WEEKDAYS} months={MONTHS} variant="plain" onChange={({ value }) => range.set(value)} />
            <Text class="font-mono text-xs text-foreground">{fill(copy.calendar.picked, { date: range() })}</Text>
          </View>
        </View>
      </Section>
    </View>
  );
}
