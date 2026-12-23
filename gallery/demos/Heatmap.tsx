import { View } from "nsh";
import { Heatmap } from "ely/shadcn";
import { copy } from "../copy/charts";
import { Section } from "../section";

const DAYS = copy.heatmap.days.split(" | ");
const HOURS = Array.from({ length: 24 }, (_, hour) => String(hour).padStart(2, "0"));
const REQUESTS = DAYS.map((_, day) =>
  HOURS.map((_, hour) => Math.round((day < 5 ? 1 : 0.45) * (120 + 1480 * Math.exp(-((hour - 13.5) ** 2) / 22)) + ((day * 7 + hour * 13) % 17) * 9)),
);
const SCALE = [copy.heatmap.low, copy.heatmap.high];

/** 0219 Heatmap: a cell per weekday and hour; press one to keep its value in sight. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.heatmap.cells}>
        <View class="w-full max-w-xl">
          <Heatmap label={copy.heatmap.requests} rows={DAYS} columns={HOURS} values={REQUESTS} legend={SCALE} />
        </View>
      </Section>
      <Section title={copy.heatmap.dots}>
        <View class="w-full max-w-xl">
          <Heatmap label={copy.heatmap.requests} rows={DAYS} columns={HOURS} values={REQUESTS} legend={SCALE} variant="dots" />
        </View>
      </Section>
    </View>
  );
}
