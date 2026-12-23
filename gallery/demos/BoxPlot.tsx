import { View } from "nsh";
import { BoxPlot } from "ely/shadcn";
import { copy } from "../copy/charts";
import { Section } from "../section";

const GROUPS = copy.boxplot.groups.split(" | ");
const SAMPLES = GROUPS.map((_, g) => Array.from({ length: 20 }, (_, i) => Math.round((Math.sin((i + 1) * (g + 3) * 1.37) * (2 + g) + g * 1.5) * 10) / 10));

/** 0223 BoxPlot: whiskers and boxes grow in; the cross line or a finger reads a group's median and quartiles. Points shows every sample. */
export function Demo() {
  return (
    <View class="gap-6 w-full max-w-96">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <BoxPlot label={copy.boxplot.label} groups={GROUPS} values={SAMPLES} unit={copy.boxplot.unit} />
          <BoxPlot label={copy.boxplot.label} groups={GROUPS} values={SAMPLES} unit={copy.boxplot.unit} variant="points" />
        </View>
      </Section>
    </View>
  );
}
