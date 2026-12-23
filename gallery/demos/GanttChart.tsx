import { View } from "nsh";
import { GanttChart } from "ely/shadcn";
import { copy } from "../copy/data";
import { Section } from "../section";

const TASKS = copy.gantt.tasks.split(" | ");
const STARTS = [1, 3, 8, 6, 12, 18];
const DURATIONS = [5, 7, 4, 9, 6, 2];

/** 0162 GanttChart: tasks on a scale of days; press a bar to choose its task. */
export function Demo() {
  const plan = {
    label: copy.gantt.label,
    tasks: TASKS,
    starts: STARTS,
    durations: DURATIONS,
    today: 10,
    marks: [copy.gantt.today, copy.gantt.day],
    bar: copy.gantt.bar_a11y,
  };
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <GanttChart {...plan} />
          <GanttChart {...plan} variant="outline" />
        </View>
      </Section>
    </View>
  );
}
