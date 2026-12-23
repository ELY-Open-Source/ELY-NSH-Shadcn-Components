import { View } from "nsh";
import { Sparkline } from "ely/shadcn";
import { copy } from "../copy/charts";
import { Section } from "../section";

const [REQUESTS, LATENCY, ERRORS] = copy.sparkline.metrics.split(" | ");
const SERIES = {
  requests: [820, 860, 910, 880, 940, 1010, 980, 1060, 1120, 1090, 1180, 1240, 1210, 1290, 1340, 1310, 1380, 1420, 1390, 1460],
  latency: [212, 208, 219, 204, 198, 201, 192, 188, 195, 184, 179, 183, 176, 171, 174, 168, 165, 169, 162, 158],
  errors: [4, 3, 5, 4, 6, 3, 2, 4, 9, 14, 11, 6, 4, 3, 5, 4, 2, 3, 4, 3],
};

/** 0221 Sparkline: metrics in rows that line up; each ends in its latest value and its change over the line. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-md gap-4">
          <Sparkline label={REQUESTS} values={SERIES.requests} />
          <Sparkline label={LATENCY} values={SERIES.latency} unit="ms" />
          <Sparkline label={ERRORS} values={SERIES.errors} variant="bars" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="w-full max-w-md gap-4">
          <Sparkline label={REQUESTS} values={SERIES.requests} size="small" />
          <Sparkline label={REQUESTS} values={SERIES.requests} />
          <Sparkline label={REQUESTS} values={SERIES.requests} size="large" />
        </View>
      </Section>
    </View>
  );
}
