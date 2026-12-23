import { View } from "nsh";
import { SplitButton, type SplitButtonProps } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/buttons";
import { Section } from "../section";

const ITEMS = copy.split.items.split(" | ");

/** 0005 SplitButton: the main action, and a chevron that opens the others. */
export function Demo() {
  const split = (props?: Partial<SplitButtonProps>) => <SplitButton label={copy.split.deploy} items={ITEMS} more={copy.split.more} {...props} />;
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <HStack size="large">
          {split()}
          {split({ variant: "secondary" })}
          {split({ variant: "primary" })}
        </HStack>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack size="large">
          {split({ size: "small" })}
          {split()}
          {split({ size: "large" })}
        </HStack>
      </Section>
      <Section title={copy.sections.states}>
        <HStack size="large">
          {split({ disabled: true })}
          {split({ variant: "primary", disabled: true })}
        </HStack>
      </Section>
    </View>
  );
}
