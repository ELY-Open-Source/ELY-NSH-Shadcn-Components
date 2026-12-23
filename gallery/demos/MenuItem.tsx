import { View } from "nsh";
import { MenuItem } from "ely/shadcn";
import { copy } from "../copy/links";
import { Section } from "../section";

const [REDEPLOY, COPY, PROMOTE, ASSIGN, DELETE] = copy.menu.items.split(" | ");

/** 0115 MenuItem: rows with icons, shortcuts and a note; one unavailable, one that deletes. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-72 rounded-lg border border-border bg-popover p-1 shadow-md" role="menu" accessibilityLabel={copy.menu.label}>
          <MenuItem label={REDEPLOY} icon="turn" shortcut="⌘R" />
          <MenuItem label={COPY} icon="link" shortcut="⇧⌘C" />
          <MenuItem label={PROMOTE} icon="upload" description={copy.menu.description} />
          <MenuItem label={ASSIGN} icon="globe" disabled />
          <View class="-mx-1 my-1 h-px bg-border" />
          <MenuItem label={DELETE} icon="trash" shortcut="⌘⌫" variant="destructive" />
        </View>
      </Section>
    </View>
  );
}
