import { cleanup, signal, View } from "nsh";
import { Sparkline } from "ely/shadcn";
import { copy } from "../copy/charts";
import { Section } from "../section";

const seed = Array.from({ length: 24 }, (_, i) => Math.round((40 + Math.sin(i / 2) * 12) * 10) / 10);

/** 0221 Sparkline: the trace draws in and its last point glows vermilion beside the last value and the change. */
export function Demo() {
  const values = signal(seed);
  const timer = setInterval(() => values.set([...values().slice(1), Math.round((values()[values().length - 1] + (Math.random() - 0.5) * 8) * 10) / 10]), 1000);
  cleanup(() => clearInterval(timer));
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4 items-start">
          <Sparkline label={copy.sparkline.label} values={values()} unit={copy.barchart.bins_unit} />
          <Sparkline label={copy.sparkline.label} values={values()} unit={copy.barchart.bins_unit} variant="bars" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4 items-start">
          <Sparkline label={copy.sparkline.label} values={values()} unit={copy.barchart.bins_unit} size="small" />
          <Sparkline label={copy.sparkline.label} values={values()} unit={copy.barchart.bins_unit} size="large" />
        </View>
      </Section>
    </View>
  );
}
