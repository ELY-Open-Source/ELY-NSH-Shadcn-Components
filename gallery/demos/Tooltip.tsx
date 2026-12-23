import { View } from "nsh";
import { Tooltip } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/feedback";
import { Section } from "../section";

/** 0080 Tooltip: rest the pointer or focus the key to show the hint; a press pins it. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <HStack>
          <Tooltip label={copy.tooltip.trigger} text={copy.tooltip.text} />
          <Tooltip label={copy.tooltip.trigger} text={copy.tooltip.text} variant="outline" />
        </HStack>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <Tooltip label={copy.tooltip.trigger} text={copy.tooltip.text} size="small" />
          <Tooltip label={copy.tooltip.trigger} text={copy.tooltip.text} size="large" />
        </HStack>
      </Section>
      <Section title={copy.sections.states}>
        <Tooltip label={copy.tooltip.trigger} text={copy.tooltip.text} disabled />
      </Section>
    </View>
  );
}
