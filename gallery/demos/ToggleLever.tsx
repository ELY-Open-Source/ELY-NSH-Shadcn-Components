import { View } from "nsh";
import { ToggleLever } from "ely/shadcn";
import { copy } from "../copy/controls";
import { Section } from "../section";

const l = copy.lever;
const NAMES = l.labels.split(" | ");
const POSITIONS = l.positions.split(" | ").map((names) => names.split(" / "));

/** 0311 ToggleLever: press a lever to throw it to its next position, or drag it to one. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-8">
          <ToggleLever labels={NAMES} positions={POSITIONS} values={[0, 1, 2]} />
          <ToggleLever labels={NAMES} positions={POSITIONS} values={[1, 0, 1]} variant="rocker" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-8">
          <ToggleLever labels={NAMES} positions={POSITIONS} values={[0, 2, 1]} size="small" />
          <ToggleLever labels={NAMES} positions={POSITIONS} values={[0, 2, 1]} size="large" />
        </View>
      </Section>
    </View>
  );
}
