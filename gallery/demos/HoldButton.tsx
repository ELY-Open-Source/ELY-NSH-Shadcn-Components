import { View } from "nsh";
import { HoldButton } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/buttons";
import { Section } from "../section";

/** 0009 HoldButton: hold it until it is full; let go early and the fill runs back. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <HStack>
          <HoldButton label={copy.hold.promote} />
          <HoldButton label={copy.hold.delete} variant="destructive" />
        </HStack>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <HoldButton label={copy.hold.promote} size="small" />
          <HoldButton label={copy.hold.promote} />
          <HoldButton label={copy.hold.promote} size="large" />
        </HStack>
      </Section>
      <Section title={copy.sections.states}>
        <HStack>
          <HoldButton label={copy.hold.promote} disabled />
          <HoldButton label={copy.hold.delete} variant="destructive" disabled />
        </HStack>
      </Section>
    </View>
  );
}
