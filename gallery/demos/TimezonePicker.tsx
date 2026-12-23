import { View } from "nsh";
import { TimezonePicker, type TimezonePickerProps } from "ely/shadcn";
import { copy } from "../copy/datetime";
import { Section } from "../section";

const OFFSETS = ["+00:00", "+00:00", "+01:00", "+04:00", "+05:30", "+08:00", "+09:00", "+11:00", "-10:00", "-08:00", "-05:00", "-03:00"];
const NAMES = copy.timezone.zones.split(" | ");
const ZONES = NAMES.map((name, i) => [name, OFFSETS[i]]);
const WORDS = [copy.timezone.clear_a11y, copy.timezone.search, copy.timezone.empty];

/** 0209 TimezonePicker: each zone with its offset and the time there now. */
export function Demo() {
  const zone = (props?: Partial<TimezonePickerProps>) => <TimezonePicker label={copy.timezone.label} zones={ZONES} placeholder={copy.timezone.placeholder} words={WORDS} {...props} />;
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap items-end gap-6">
          <View class="w-full max-w-xs">{zone({ value: NAMES[6] })}</View>
          <View class="w-full max-w-xs">{zone({ value: NAMES[2], variant: "ghost" })}</View>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="w-full max-w-xs gap-6">
          {zone({ label: copy.size.small, size: "small" })}
          {zone({ label: copy.size.default })}
          {zone({ label: copy.size.large, size: "large" })}
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="w-full max-w-xs">{zone({ value: NAMES[10], disabled: true })}</View>
      </Section>
    </View>
  );
}
