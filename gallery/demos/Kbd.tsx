import { View } from "nsh";
import { Kbd } from "ely/shadcn";
import { copy } from "../copy/typography";
import { Section } from "../section";

/** 0065 Kbd: a shortcut and what it does, on muted caps or in a border. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-3">
          <Kbd keys={["⌘", "K"]} action={copy.kbd.menu} />
          <Kbd keys={["⌘", "⇧", "F"]} action={copy.kbd.search} />
          <Kbd keys={["Ctrl", "J"]} action={copy.kbd.logs} variant="outline" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-center gap-4">
          <Kbd keys={["⌘", "K"]} size="small" />
          <Kbd keys={["⌘", "K"]} />
          <Kbd keys={["⌘", "K"]} size="large" />
        </View>
      </Section>
    </View>
  );
}
