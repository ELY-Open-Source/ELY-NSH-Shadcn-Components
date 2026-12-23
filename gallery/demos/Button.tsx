import { signal, Text, View } from "nsh";
import { Button } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy, fill } from "../copy/buttons";
import { Section } from "../section";

/** 0001 Button, with 0006 LinkButton as its link variant: its looks, sizes and states. */
export function Demo() {
  const pressed = signal(0);
  const press = () => pressed.set(pressed() + 1);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-2 items-start">
          <Button label={copy.button.accent} variant="default" onPress={press} />
          <Button label={copy.button.primary} variant="default" onPress={press} />
          <Button label={copy.button.outline} onPress={press} />
          <Button label={copy.button.quiet} variant="ghost" onPress={press} />
          <Button label={copy.link.docs} variant="link" onPress={press} />
          <Button label={copy.link.changelog} variant="link" onPress={press} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <Button label={copy.button.small} size="small" onPress={press} />
          <Button label={copy.button.default} onPress={press} />
          <Button label={copy.button.large} size="large" onPress={press} />
        </HStack>
      </Section>
      <Section title={copy.sections.states}>
        <View class="gap-2 items-start">
          <Button label={copy.button.disabled} disabled />
          <Text class="font-mono text-xs text-foreground">{fill(copy.button.pressed, { n: pressed() })}</Text>
        </View>
      </Section>
    </View>
  );
}
