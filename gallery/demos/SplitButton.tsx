import { signal, Text, View } from "nsh";
import { SplitButton } from "ely/shadcn";
import { copy, fill } from "../copy/buttons";
import { Section } from "../section";

const ITEMS = [copy.split.saveToDrive, copy.split.exportCsv, copy.split.deleteRecord];

/** 0005 SplitButton: the main action, and a chevron opening the others. */
export function Demo() {
  const last = signal("-");
  const split = (label: string, variant?: "primary" | "accent", size?: "small" | "large", disabled?: boolean) => (
    <SplitButton
      label={label}
      items={ITEMS}
      more={copy.split.more}
      variant={variant}
      size={size}
      disabled={disabled}
      onPress={() => last.set(label)}
      onSelect={({ index }) => last.set(ITEMS[index])}
    />
  );
  return (
    <View class="gap-6 items-start">
      <Section title={copy.sections.variants}>
        <View class="gap-2 items-start">
          {split(copy.split.export)}
          {split(copy.split.export, "primary")}
          {split(copy.split.runNow, "accent")}
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-2 items-start">
          {split(copy.split.export, undefined, "small")}
          {split(copy.split.export, undefined, "large")}
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="gap-2 items-start">
          {split(copy.split.export, undefined, undefined, true)}
          <Text class="font-mono text-xs text-foreground">{fill(copy.split.last, { action: last() })}</Text>
        </View>
      </Section>
    </View>
  );
}
