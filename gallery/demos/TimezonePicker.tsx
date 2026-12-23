import { signal, View } from "nsh";
import { TimezonePicker } from "ely/shadcn";
import { copy } from "../copy/datetime";
import { Section } from "../section";

const OFFSETS = ["+00:00", "+00:00", "+01:00", "-05:00", "-08:00", "+09:00", "+08:00", "+11:00"];
const NAMES = copy.timezone.zones.split(" | ");
const ZONES = NAMES.map((name, i) => [name, OFFSETS[i]]);

/** 0209 TimezonePicker: every row's clock ticks live; the box's clock rolls in when the zone changes. */
export function Demo() {
  const zone = signal(NAMES[5]);
  const picker = (variant?: "quiet", size?: "small" | "large", disabled?: boolean) => (
    <TimezonePicker label={copy.timezone.label} zones={ZONES} value={zone()} placeholder={copy.timezone.placeholder} clear={copy.timezone.clear_a11y} variant={variant} size={size} disabled={disabled} onChange={({ value }) => zone.set(value)} />
  );
  return (
    <View class="gap-6 w-full max-w-96">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          {picker()}
          {picker("quiet")}
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          {picker(undefined, "small")}
          {picker(undefined, "large")}
        </View>
      </Section>
      <Section title={copy.sections.states}>{picker(undefined, undefined, true)}</Section>
    </View>
  );
}
