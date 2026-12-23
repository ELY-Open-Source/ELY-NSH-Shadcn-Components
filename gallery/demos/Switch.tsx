import { View } from "nsh";
import { Switch } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/switches";
import { Section } from "../section";

/** 0043 Switch: beside its label, or at the end of a settings row. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <Switch label={copy.switch.auto} hint={copy.switch.auto_hint} checked />
          <View class="w-full max-w-lg rounded-xl border border-border">
            <View class="border-b border-border p-4">
              <Switch label={copy.switch.preview} hint={copy.switch.preview_hint} variant="row" checked />
            </View>
            <View class="p-4">
              <Switch label={copy.switch.protect} hint={copy.switch.protect_hint} variant="row" />
            </View>
          </View>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack size="large">
          <Switch label={copy.size.small} size="small" checked />
          <Switch label={copy.size.default} checked />
          <Switch label={copy.size.large} size="large" checked />
        </HStack>
      </Section>
      <Section title={copy.sections.states}>
        <View class="gap-4">
          <Switch label={copy.switch.auto} on={copy.switch.on} off={copy.switch.off} checked />
          <Switch label={copy.switch.auto} on={copy.switch.on} off={copy.switch.off} checked disabled />
          <Switch label={copy.switch.protect} on={copy.switch.on} off={copy.switch.off} disabled />
        </View>
      </Section>
    </View>
  );
}
