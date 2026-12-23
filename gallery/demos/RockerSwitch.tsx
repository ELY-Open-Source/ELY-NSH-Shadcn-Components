import { View } from "nsh";
import { RockerSwitch } from "ely/shadcn";
import { copy } from "../copy/switches";
import { Section } from "../section";

/** 0047 RockerSwitch: a switch that leans to its on or off half. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-10">
          <RockerSwitch label={copy.rocker.maintenance} on="I" off="O" />
          <RockerSwitch label={copy.rocker.cache} on={copy.switch.on} off={copy.switch.off} checked variant="primary" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-end gap-10">
          <RockerSwitch label={copy.size.small} on="I" off="O" checked size="small" />
          <RockerSwitch label={copy.size.default} on="I" off="O" checked />
          <RockerSwitch label={copy.size.large} on="I" off="O" checked size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="flex-row flex-wrap gap-10">
          <RockerSwitch label={copy.rocker.maintenance} on="I" off="O" disabled />
          <RockerSwitch label={copy.rocker.cache} on={copy.switch.on} off={copy.switch.off} checked variant="primary" disabled />
        </View>
      </Section>
    </View>
  );
}
