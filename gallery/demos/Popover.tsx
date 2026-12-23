import { Text, View } from "nsh";
import { Popover } from "ely/shadcn";
import { copy } from "../copy/overlays";
import { Section } from "../section";

/** 0186 Popover: the key's glyph turns as the card drops in beside it. */
export function Demo() {
  const pop = (variant?: "ink") => (
    <Popover trigger={copy.popover.trigger} title={copy.popover.title} close={copy.popover.close_a11y} variant={variant}>
      <Text class="text-sm">{copy.popover.body}</Text>
    </Popover>
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-6">
          {pop()}
          {pop("ink")}
        </View>
      </Section>
    </View>
  );
}
