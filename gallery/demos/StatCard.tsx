import { View } from "nsh";
import { StatCard } from "ely/shadcn";
import { copy } from "../copy/data";
import { Section } from "../section";

const [REVENUE, VISITORS, ERRORS] = copy.stat.labels.split(" | ");
const words = { up: copy.stat.up_a11y, down: copy.stat.down_a11y };

/** 0156 StatCard: the arrow follows the sign of the change; the line, the change and the note are optional. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-4">
          <View class="min-w-52 flex-1">
            <StatCard {...words} label={REVENUE} value="$45,231.89" delta="+20.1%" period={copy.stat.period} trend={[21, 24, 23, 28, 27, 33, 31, 36, 40, 45]} />
          </View>
          <View class="min-w-52 flex-1">
            <StatCard {...words} label={VISITORS} value="12,304" delta="+8.4%" period={copy.stat.period} trend={[9, 11, 10, 10.5, 9.8, 11.2, 10.9, 11.6, 12, 12.3]} variant="primary" />
          </View>
          <View class="min-w-52 flex-1">
            <StatCard {...words} label={ERRORS} value="0.42%" delta="-0.06%" period={copy.stat.period} trend={[0.61, 0.58, 0.63, 0.55, 0.52, 0.54, 0.49, 0.47, 0.48, 0.42]} />
          </View>
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="flex-row flex-wrap gap-4">
          <View class="min-w-52 flex-1">
            <StatCard {...words} label={VISITORS} value="12,304" delta="+8.4%" period={copy.stat.period} />
          </View>
          <View class="min-w-52 flex-1">
            <StatCard label={ERRORS} value="0.42%" />
          </View>
        </View>
      </Section>
    </View>
  );
}
