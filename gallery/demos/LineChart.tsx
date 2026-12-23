import { cleanup, signal, View } from "nsh";
import { LineChart } from "ely/shadcn";
import { copy } from "../copy/charts";
import { Section } from "../section";

const HOURS = Array.from({ length: 24 }, (_, hour) => `${String(hour).padStart(2, "0")}:00`);
const REQUESTS = [
  [1240, 980, 860, 790, 840, 1120, 1680, 2540, 3320, 3890, 4210, 4350, 4180, 4420, 4610, 4480, 4120, 3760, 3410, 3050, 2720, 2310, 1880, 1520],
  [310, 240, 210, 180, 190, 260, 420, 690, 980, 1240, 1390, 1310, 1080, 1290, 1440, 1380, 1210, 940, 720, 560, 480, 430, 390, 340],
];
const BANDWIDTH = [
  [42, 36, 31, 29, 33, 45, 68, 96, 121, 138, 146, 151, 144, 149, 158, 152, 141, 128, 117, 104, 92, 78, 63, 51],
  [18, 15, 13, 12, 14, 19, 27, 38, 46, 52, 55, 58, 54, 57, 61, 58, 53, 48, 43, 39, 34, 29, 24, 20],
];

/** 0211 LineChart, with 0212 AreaChart as its area variant. */
export function Demo() {
  const latency = signal(Array.from({ length: 40 }, (_, i) => Math.round(142 + Math.sin(i / 3) * 14 + Math.sin(i * 1.7) * 6)));
  const timer = setInterval(() => latency.set([...latency().slice(1), Math.round(142 + (Math.random() - 0.5) * 44)]), 1000);
  cleanup(() => clearInterval(timer));
  return (
    <View class="gap-8">
      <Section title={copy.linechart.line}>
        <View class="w-full max-w-xl">
          <LineChart label={copy.linechart.requests} series={copy.linechart.environments.split(" | ")} values={REQUESTS} ticks={HOURS} />
        </View>
      </Section>
      <Section title={copy.linechart.area}>
        <View class="w-full max-w-xl">
          <LineChart label={copy.linechart.bandwidth} series={copy.linechart.sources.split(" | ")} values={BANDWIDTH} ticks={HOURS} unit="GB" variant="area" />
        </View>
      </Section>
      <Section title={copy.linechart.live}>
        <View class="w-full max-w-xl">
          <LineChart label={copy.linechart.latency} values={[latency()]} unit="ms" />
        </View>
      </Section>
    </View>
  );
}
