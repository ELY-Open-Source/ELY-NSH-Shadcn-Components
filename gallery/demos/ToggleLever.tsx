import { View } from "nsh";
import { ToggleLever } from "ely/shadcn";
import { copy } from "../copy/controls";
import { Section } from "../section";

const l = copy.lever;
const NAMES = l.labels.split(" | ");
const POSITIONS = l.positions.split(" | ").map((p) => p.split(" / "));

/** 0311 ToggleLever: a press throws the lever to its next position; a drag drops it in the nearest. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <ToggleLever labels={NAMES} positions={POSITIONS} values={[0, 1, 0]} />
          <ToggleLever labels={NAMES} positions={POSITIONS} values={[1, 2, 1]} variant="rocker" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <ToggleLever labels={NAMES} positions={POSITIONS} size="small" />
          <ToggleLever labels={NAMES} positions={POSITIONS} size="large" />
        </View>
      </Section>
    </View>
  );
}
