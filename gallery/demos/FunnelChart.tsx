import { View } from "nsh";
import { FunnelChart } from "ely/shadcn";
import { copy } from "../copy/charts";
import { Section } from "../section";

const STAGES = copy.funnel.stages.split(" | ");
const COUNTS = [1280, 1194, 1036, 782, 416];

/** 0227 FunnelChart: press a stage for its count and its loss since the stage before. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.funnel.centered}>
        <View class="w-full max-w-xl">
          <FunnelChart label={copy.funnel.deployments} stages={STAGES} values={COUNTS} unit={copy.funnel.unit} />
        </View>
      </Section>
      <Section title={copy.funnel.steps}>
        <View class="w-full max-w-xl">
          <FunnelChart label={copy.funnel.deployments} stages={STAGES} values={COUNTS} unit={copy.funnel.unit} variant="steps" />
        </View>
      </Section>
    </View>
  );
}
