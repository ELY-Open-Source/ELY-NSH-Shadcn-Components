import { signal, Text, View } from "nsh";
import { BackButton } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/links";
import { Section } from "../section";

/** 0117 BackButton: hover pulls the arrow left, a press shoots it out. */
export function Demo() {
  const backs = signal(0);
  const press = () => backs.set(backs() + 1);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <HStack>
            <BackButton label={copy.back.label} announce={copy.back.a11y} onPress={press} />
            <Text class="font-mono text-xs text-foreground self-center">{copy.back.current}</Text>
          </HStack>
          <HStack>
            <BackButton label={copy.back.label} announce={copy.back.a11y} parent={copy.back.parent} variant="bare" onPress={press} />
            <Text class="font-mono text-xs text-foreground self-center">{copy.back.current}</Text>
          </HStack>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <BackButton label={copy.back.label} announce={copy.back.a11y} size="small" onPress={press} />
          <BackButton label={copy.back.label} announce={copy.back.a11y} size="large" onPress={press} />
        </HStack>
      </Section>
      <Text class="font-mono text-xs text-muted-foreground">{"<".repeat(backs() % 12)}</Text>
    </View>
  );
}
