import { View } from "nsh";
import { Switch } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/switches";
import { Section } from "../section";

/** 0043 Switch: the thumb slides and the track fills; the dot variant slides an ink dot. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <HStack>
          <Switch label={copy.switch.label} hint={copy.switch.hint} on={copy.switch.on} off={copy.switch.off} checked />
          <Switch label={copy.switch.label} on={copy.switch.on} off={copy.switch.off} variant="dot" />
        </HStack>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <Switch label={copy.switch.label} on={copy.switch.on} off={copy.switch.off} size="small" checked />
          <Switch label={copy.switch.label} on={copy.switch.on} off={copy.switch.off} size="large" checked />
        </HStack>
      </Section>
      <Section title={copy.sections.states}>
        <HStack>
          <Switch label={copy.switch.label} on={copy.switch.on} off={copy.switch.off} disabled />
          <Switch label={copy.switch.label} on={copy.switch.on} off={copy.switch.off} checked disabled />
        </HStack>
      </Section>
    </View>
  );
}
