import { View } from "nsh";
import { FunnelChart } from "ely/shadcn";
import { copy } from "../copy/charts";
import { Section } from "../section";

const STAGES = copy.funnel.stages.split(" | ");
const VALUES = [128, 112, 96, 71, 64];

/** 0227 FunnelChart: bars grow out stage by stage; a press reads a stage and its drop. Steps keeps the stage before as a ghost. */
export function Demo() {
  return (
    <View class="gap-6 w-full max-w-96">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <FunnelChart label={copy.funnel.label} stages={STAGES} values={VALUES} />
          <FunnelChart label={copy.funnel.label} stages={STAGES} values={VALUES} variant="steps" />
        </View>
      </Section>
    </View>
  );
}
