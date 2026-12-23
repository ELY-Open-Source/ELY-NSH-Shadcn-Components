import { signal, View } from "nsh";
import { Button, NumberDisplay } from "ely/shadcn";
import { copy } from "../copy/typography";
import { Section } from "../section";

const WEEKS = [
  { visitors: 12480, latency: 142, errors: 0.12, traffic: 12.4 },
  { visitors: 9867, latency: 168, errors: 0.31, traffic: -20.9 },
  { visitors: 10203, latency: 97, errors: 0.08, traffic: 3.4 },
];

/** 0070 NumberDisplay: the figures of a dashboard; each digit rolls to its new value when they are refreshed. */
export function Demo() {
  const at = signal(0);
  const week = () => WEEKS[at()];
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="items-start gap-6">
          <View class="flex-row flex-wrap gap-y-6">
            <View class="w-32">
              <NumberDisplay label={copy.numdisplay.visitors} value={week().visitors} />
            </View>
            <View class="w-32">
              <NumberDisplay label={copy.numdisplay.latency} value={week().latency} unit={copy.numdisplay.ms} />
            </View>
            <View class="w-32">
              <NumberDisplay label={copy.numdisplay.errors} value={week().errors} decimals={2} unit="%" />
            </View>
            <View class="w-32">
              <NumberDisplay label={copy.numdisplay.traffic} value={week().traffic} decimals={1} unit="%" variant="delta" />
            </View>
          </View>
          <Button label={copy.numdisplay.refresh} icon="turn" variant="outline" size="small" onPress={() => at.set((at() + 1) % WEEKS.length)} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-end gap-10">
          <NumberDisplay value={week().latency} unit={copy.numdisplay.ms} size="small" />
          <NumberDisplay value={week().latency} unit={copy.numdisplay.ms} />
          <NumberDisplay value={week().latency} unit={copy.numdisplay.ms} size="large" />
        </View>
      </Section>
    </View>
  );
}
