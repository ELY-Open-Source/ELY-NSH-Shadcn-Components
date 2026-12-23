import { View } from "nsh";
import { PickerWheel, type PickerWheelProps } from "ely/shadcn";
import { copy } from "../copy/mobile";
import { Section } from "../section";

const two = (n: number) => String(n).padStart(2, "0");
const HOURS = Array.from({ length: 24 }, (_, n) => two(n));
const MINUTES = Array.from({ length: 12 }, (_, n) => two(n * 5));
const COLUMNS = [copy.wheel.days.split(" | "), HOURS, MINUTES];
const NAMES = copy.wheel.columns.split(" | ");

/** 0297 PickerWheel: when a scheduled deployment runs. */
export function Demo() {
  const phone = (props?: Partial<PickerWheelProps>) => (
    <View class="w-full max-w-sm overflow-hidden rounded-xl border border-border bg-background p-4">
      <PickerWheel label={copy.wheel.label} names={NAMES} columns={COLUMNS} values={[1, 9, 6]} {...props} />
    </View>
  );
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {phone()}
          {phone({ variant: "flat" })}
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          {phone({ size: "small" })}
          {phone({ size: "large" })}
        </View>
      </Section>
    </View>
  );
}
