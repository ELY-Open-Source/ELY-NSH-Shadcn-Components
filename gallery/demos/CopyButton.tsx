import { signal, Text, View } from "nsh";
import { CopyButton } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/buttons";
import { Section } from "../section";

/** 0008 CopyButton: copies a value, the glyph turns to a check for a moment. */
export function Demo() {
  const copied = signal(false);
  const done = () => copied.set(true);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <HStack>
          <Text class="font-mono text-sm text-foreground">{copy.copy.value}</Text>
          <CopyButton value={copy.copy.value} label={copy.copy.label} onCopy={done} />
          <CopyButton value={copy.copy.value} label={copy.copy.label} variant="ghost" onCopy={done} />
        </HStack>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <CopyButton value={copy.copy.value} label={copy.copy.label} size="small" onCopy={done} />
          <CopyButton value={copy.copy.value} label={copy.copy.label} onCopy={done} />
          <CopyButton value={copy.copy.value} label={copy.copy.label} size="large" onCopy={done} />
        </HStack>
      </Section>
      <Section title={copy.sections.states}>
        {copied() ? <Text class="font-mono text-xs text-foreground">{copy.copy.copied}</Text> : <View />}
      </Section>
    </View>
  );
}
