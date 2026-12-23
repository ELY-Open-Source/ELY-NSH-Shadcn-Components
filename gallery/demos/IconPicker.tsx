import { View } from "nsh";
import { IconPicker, type IconPickerProps } from "ely/shadcn";
import { copy } from "../copy/selection";
import { Section } from "../section";

const NAMES = copy.picker.names.split(" | ");

/** 0040 IconPicker: type to narrow the icons, then pick one. */
export function Demo() {
  const picker = (props?: Partial<IconPickerProps>) => <IconPicker label={copy.picker.label} names={NAMES} search={copy.picker.search} empty={copy.picker.empty} value={9} {...props} />;
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-xs">{picker()}</View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-start gap-6">
          <View class="w-full max-w-xs">{picker({ label: copy.size.small, size: "small" })}</View>
          <View class="w-full max-w-xs">{picker({ label: copy.size.large, size: "large" })}</View>
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="w-full max-w-xs">{picker({ disabled: true })}</View>
      </Section>
    </View>
  );
}
