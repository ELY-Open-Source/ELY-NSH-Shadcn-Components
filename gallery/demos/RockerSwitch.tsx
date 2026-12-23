import { signal, Text, View } from "nsh";
import { RockerSwitch } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy, fill } from "../copy/switches";
import { Section } from "../section";

/** 0047 RockerSwitch: the block rocks to the lit face; the readout follows. */
export function Demo() {
  const on = signal(true);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <HStack>
            <RockerSwitch label={copy.rocker.label} on={copy.rocker.on} off={copy.rocker.off} checked={on()} onChange={({ value }) => on.set(value)} />
            <RockerSwitch label={copy.rocker.label} on={copy.rocker.on} off={copy.rocker.off} variant="ink" />
          </HStack>
          <Text class="font-mono text-xs text-foreground">{fill(copy.rocker.value, { state: on() ? copy.rocker.on : copy.rocker.off })}</Text>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <RockerSwitch label={copy.rocker.label} on={copy.rocker.on} off={copy.rocker.off} checked size="small" />
          <RockerSwitch label={copy.rocker.label} on={copy.rocker.on} off={copy.rocker.off} checked size="large" />
        </HStack>
      </Section>
      <Section title={copy.sections.states}>
        <RockerSwitch label={copy.rocker.label} on={copy.rocker.on} off={copy.rocker.off} disabled />
      </Section>
    </View>
  );
}
