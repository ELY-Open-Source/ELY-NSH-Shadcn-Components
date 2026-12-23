import { cleanup, signal, View } from "nsh";
import { GaugeChart } from "ely/shadcn";
import { copy } from "../copy/charts";
import { Section } from "../section";

const PLAN = ["0", "1,000"];
const LOAD = ["0%", "100%"];

/** 0228 GaugeChart: a band for a value of a limit, a needle for one that moves. */
export function Demo() {
  const load = signal(62);
  const timer = setInterval(() => load.set(Math.round(62 + (Math.random() - 0.5) * 36)), 2000);
  cleanup(() => clearInterval(timer));
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-12">
          <GaugeChart label={copy.gauge.bandwidth} value={742} max={1000} unit="GB" marks={PLAN} />
          <GaugeChart label={copy.gauge.cpu} value={load()} unit="%" marks={LOAD} variant="meter" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-end gap-8">
          <GaugeChart label={copy.size.small} value={742} max={1000} unit="GB" marks={PLAN} size="small" />
          <GaugeChart label={copy.size.default} value={742} max={1000} unit="GB" marks={PLAN} />
          <GaugeChart label={copy.size.large} value={742} max={1000} unit="GB" marks={PLAN} size="large" />
        </View>
      </Section>
    </View>
  );
}
