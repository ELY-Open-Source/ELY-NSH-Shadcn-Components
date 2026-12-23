import { View } from "nsh";
import { Tooltip } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/feedback";
import { Section } from "../section";

/** 0080 Tooltip: what a button does, shown under a resting pointer, with the keyboard focus or pinned by a press. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <HStack>
          <Tooltip label={copy.tooltip.promote} text={copy.tooltip.promote_text} />
          <Tooltip label={copy.tooltip.rollback} text={copy.tooltip.rollback_text} variant="outline" />
        </HStack>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <Tooltip label={copy.tooltip.promote} text={copy.tooltip.promote_text} size="small" />
          <Tooltip label={copy.tooltip.promote} text={copy.tooltip.promote_text} />
          <Tooltip label={copy.tooltip.promote} text={copy.tooltip.promote_text} size="large" />
        </HStack>
      </Section>
      <Section title={copy.sections.states}>
        <HStack>
          <Tooltip label={copy.tooltip.promote} text={copy.tooltip.promote_text} disabled />
        </HStack>
      </Section>
    </View>
  );
}
