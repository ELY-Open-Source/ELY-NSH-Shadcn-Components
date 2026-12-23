import { View } from "nsh";
import { IconButton } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/buttons";
import { Section } from "../section";

/** 0002 IconButton, with 0007 FloatingActionButton and 0012 CloseButton as its variants. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <HStack>
          <IconButton glyph="sliders" label={copy.iconButton.settings} />
          <IconButton glyph="plus" label={copy.iconButton.add} variant="primary" />
          <IconButton glyph="search" label={copy.iconButton.search} variant="secondary" />
          <IconButton glyph="bell" label={copy.iconButton.notifications} variant="ghost" />
          <IconButton label={copy.close.label} variant="close" />
          <IconButton glyph="plus" label={copy.fab.create} variant="floating" />
        </HStack>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <IconButton glyph="more" label={copy.iconButton.more} size="small" />
          <IconButton glyph="more" label={copy.iconButton.more} />
          <IconButton glyph="more" label={copy.iconButton.more} size="large" />
        </HStack>
      </Section>
      <Section title={copy.sections.states}>
        <HStack>
          <IconButton glyph="sliders" label={copy.iconButton.settings} disabled />
          <IconButton glyph="plus" label={copy.iconButton.add} variant="primary" disabled />
          <IconButton glyph="search" label={copy.iconButton.search} variant="secondary" disabled />
          <IconButton glyph="bell" label={copy.iconButton.notifications} variant="ghost" disabled />
        </HStack>
      </Section>
    </View>
  );
}
