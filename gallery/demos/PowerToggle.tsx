import { signal, Text, View } from "nsh";
import { PowerToggle } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy, fill } from "../copy/switches";
import { Section } from "../section";

/** 0048 PowerToggle: the disc swells out of the power glyph; the status LED follows. */
export function Demo() {
  const on = signal(true);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <HStack>
            <PowerToggle label={copy.power.label} on={copy.power.on} off={copy.power.off} checked={on()} onChange={({ value }) => on.set(value)} />
            <PowerToggle label={copy.power.label} on={copy.power.on} off={copy.power.off} />
          </HStack>
          <Text class="font-mono text-xs text-foreground">{fill(copy.power.value, { state: on() ? copy.power.on : copy.power.off })}</Text>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <PowerToggle label={copy.power.label} on={copy.power.on} off={copy.power.off} checked size="small" />
          <PowerToggle label={copy.power.label} on={copy.power.on} off={copy.power.off} checked size="large" />
        </HStack>
      </Section>
      <Section title={copy.sections.states}>
        <PowerToggle label={copy.power.label} on={copy.power.on} off={copy.power.off} disabled />
      </Section>
    </View>
  );
}
