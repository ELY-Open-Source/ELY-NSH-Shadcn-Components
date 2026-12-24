import { signal, View, type JSX } from "nsh";
import { DataTable, KpiStrip, LineChart, SegmentedControl, SideBar, StatCard } from "ely/shadcn";
import { copy as charts } from "../copy/charts";
import { copy as data } from "../copy/data";
import { copy as navigation } from "../copy/navigation";
import { copy as selection } from "../copy/selection";

const words = { up: data.stat.up_a11y, down: data.stat.down_a11y, period: data.stat.period };
const [REVENUE, VISITORS, ERRORS] = data.stat.labels.split(" | ");
const [PRODUCTION, PREVIEW] = data.table.environments.split(" | ");
const RANGES = selection.segment.items.split(" | ");
const GLYPHS = ["home", "branch", "globe", "terminal", "users", "activity", "creditCard"] as const;
const DEPLOYMENTS = [
  ["dpl_9Kx2Tq", "acme-web", PRODUCTION, "42", "18,204"],
  ["dpl_4mVb7c", "acme-api", PRODUCTION, "31", "96,310"],
  ["dpl_Zp81Lw", "acme-web", PREVIEW, "44", "212"],
  ["dpl_h2RsN0", "acme-docs", PRODUCTION, "18", "4,087"],
  ["dpl_Q6yJd3", "acme-api", PREVIEW, "29", "58"],
];
const POINTS = 24;

/** What range `index` shows: each has a rhythm of its own. */
const traffic = (index: number) => [4200, 1300].map((most, line) => Array.from({ length: POINTS }, (_, i) => Math.round(most * (0.62 + 0.3 * Math.sin((i / POINTS) * (index + 1) * Math.PI * 2 - 1.4 + line * 0.5) + 0.06 * Math.sin(i * 2.3 + index)))));
const HOURS = Array.from({ length: POINTS }, (_, hour) => `${String(hour).padStart(2, "0")}:00`);

/** A piece of the dashboard that the website flies in on its own. */
const Tile = (props: { name: string; class?: string; children?: JSX.Element }) => (
  <View testID={`tile-${props.name}`} class={props.class}>
    {props.children}
  </View>
);

/** A dashboard made of the library alone: the website puts it together piece by piece. */
export function Demo() {
  const [at, range] = [signal(0), signal(0)];
  return (
    <View class="flex-row gap-4">
      <Tile name="side" class="max-md:hidden">
        <SideBar label={navigation.sidebar.label} sections={navigation.sidebar.sections.split(" | ")} items={navigation.sidebar.items.split(" | ")} members={[0, 0, 0, 0, 1, 1, 1]} glyphs={[...GLYPHS]} current={at()} footer={navigation.sidebar.footer} variant="floating" onNavigate={({ index }) => at.set(index)} />
      </Tile>
      <View class="min-w-0 flex-1 gap-4">
        <View class="flex-row gap-4">
          <Tile name="revenue" class="min-w-0 flex-1">
            <StatCard {...words} label={REVENUE} value="$45,231.89" delta="+20.1%" trend={[21, 24, 23, 28, 27, 33, 31, 36, 40, 45]} />
          </Tile>
          <Tile name="visitors" class="min-w-0 flex-1 max-md:hidden">
            <StatCard {...words} label={VISITORS} value="12,304" delta="+8.4%" trend={[9, 11, 10, 10.5, 9.8, 11.2, 10.9, 11.6, 12, 12.3]} variant="primary" />
          </Tile>
          <Tile name="errors" class="min-w-0 flex-1 max-md:hidden">
            <StatCard {...words} label={ERRORS} value="0.42%" delta="-0.06%" trend={[0.61, 0.58, 0.63, 0.55, 0.52, 0.54, 0.49, 0.47, 0.48, 0.42]} />
          </Tile>
        </View>
        <View class="flex-row gap-4">
          <Tile name="traffic" class="min-w-0 flex-5">
            <View class="h-full gap-4 rounded-xl border border-border bg-card p-6 shadow-sm">
              <SegmentedControl label={selection.segment.label} items={RANGES} value={range()} size="small" onChange={({ index }) => range.set(index)} />
              <LineChart label={charts.linechart.requests} series={charts.linechart.environments.split(" | ")} values={traffic(range())} ticks={HOURS} variant="area" />
            </View>
          </Tile>
          <View class="min-w-0 flex-6 gap-4 max-md:hidden">
            <Tile name="deployments">
              <DataTable label={data.table.label} columns={data.table.columns.split(" | ")} rows={DEPLOYMENTS} sort={data.table.sort_a11y} empty={data.table.empty} />
            </Tile>
            <Tile name="usage">
              <KpiStrip label={data.kpi.label} items={data.kpi.items.split(" | ").slice(0, 4)} values={["1.28M", "96.4 GB", "0.42%", "184 ms"]} />
            </Tile>
          </View>
        </View>
      </View>
    </View>
  );
}
