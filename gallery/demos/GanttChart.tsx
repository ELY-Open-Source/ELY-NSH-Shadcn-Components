import { View } from "nsh";
import { GanttChart } from "ely/shadcn";
import { copy } from "../copy/data";
import { Section } from "../section";

const TASKS = copy.gantt.tasks.split(" | ");
const STARTS = copy.gantt.starts.split(" | ").map(Number);
const DURATIONS = copy.gantt.durations.split(" | ").map(Number);

/** 0162 GanttChart: bars draw out one after another; the vermilion rule marks today. */
export function Demo() {
  const chart = (variant?: "ruled") => (
    <GanttChart label={copy.gantt.label} tasks={TASKS} starts={STARTS} durations={DURATIONS} today={11} marks={[copy.gantt.today, copy.gantt.day]} bar={copy.gantt.bar_a11y} variant={variant} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {chart()}
          {chart("ruled")}
        </View>
      </Section>
    </View>
  );
}
