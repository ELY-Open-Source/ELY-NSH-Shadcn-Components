import { signal, Text, View } from "nsh";
import { IconButton } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy, fill } from "../copy/buttons";
import { Section } from "../section";

/** 0002 IconButton, with 0007 FloatingActionButton and 0012 CloseButton as its variants. */
export function Demo() {
  const pressed = signal(0);
  const closed = signal(false);
  const press = () => pressed.set(pressed() + 1);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <HStack>
          <IconButton glyph="plus" label={copy.iconButton.add} onPress={press} />
          <IconButton glyph="menu" label={copy.iconButton.settings} variant="primary" onPress={press} />
          <IconButton glyph="play" label={copy.iconButton.play} variant="primary" onPress={press} />
          <IconButton glyph="power" label={copy.iconButton.power} variant="ghost" onPress={press} />
          <IconButton glyph="plus" label={copy.fab.create} variant="floating" onPress={press} />
          <IconButton label={copy.close.label} variant="close" onPress={() => closed.set(true)} />
        </HStack>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <IconButton glyph="plus" label={copy.iconButton.add} size="small" onPress={press} />
          <IconButton glyph="plus" label={copy.iconButton.add} onPress={press} />
          <IconButton glyph="plus" label={copy.iconButton.add} size="large" onPress={press} />
        </HStack>
      </Section>
      <Section title={copy.sections.states}>
        <View class="gap-2 items-start">
          <IconButton glyph="power" label={copy.iconButton.power} disabled />
          <Text class="font-mono text-xs text-foreground">{fill(copy.iconButton.pressed, { n: pressed() })}</Text>
          {closed() ? <Text class="font-mono text-xs text-foreground">{copy.close.closed}</Text> : null}
        </View>
      </Section>
    </View>
  );
}
