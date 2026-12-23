import { View } from "nsh";
import { PickerWheel } from "ely/shadcn";
import { copy } from "../copy/mobile";
import { Section } from "../section";

const w = copy.wheel;
const TEMPOS = Array.from({ length: 201 }, (_, n) => String(n + 40));
const COLUMNS = [w.presets.split(" | "), TEMPOS, w.units.split(" | ")];

/** 0297 PickerWheel: a fling glides and snaps one row at a time; rows tilt and fade away from the window, which flashes as a column rests. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <PickerWheel label={w.label} names={w.columns.split(" | ")} columns={COLUMNS} values={[1, 80, 0]} />
          <PickerWheel label={w.label} names={w.columns.split(" | ")} columns={COLUMNS} values={[1, 80, 0]} size="large" variant="flat" />
        </View>
      </Section>
    </View>
  );
}
