import { View } from "nsh";
import { StatusDot } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/feedback";
import { Section } from "../section";

/** 0075 StatusDot: online sends out a sonar ring, busy blinks, idle is half lit, offline is an empty ring. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <HStack>
          <StatusDot label={copy.status.online} />
          <StatusDot label={copy.status.idle} variant="idle" />
          <StatusDot label={copy.status.busy} variant="busy" />
          <StatusDot label={copy.status.offline} variant="offline" />
        </HStack>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <StatusDot label={copy.status.online} size="small" />
          <StatusDot label={copy.status.busy} variant="busy" size="large" />
        </HStack>
      </Section>
    </View>
  );
}
