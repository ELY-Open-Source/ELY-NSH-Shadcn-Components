import { signal, Text, View } from "nsh";
import { Button, Drawer, NavItem, Select, TextField } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/overlays";
import { Section } from "../section";

const ROWS = copy.drawer.rows.split(" | ");
const VALUES = copy.drawer.values.split(" | ");
const PAGES = copy.drawer.nav_items.split(" | ");
const GLYPHS = ["home", "activity", "globe", "terminal", "creditCard", "settings"] as const;
const ROLES = copy.sheet.roles.split(" | ").map((title) => ({ value: title, title }));

/** 0183 Drawer: details from the right, a menu from the left and, as 0184 Sheet, a form from the bottom. */
export function Demo() {
  const open = signal<"right" | "left" | "bottom" | null>(null);
  const page = signal(1);
  const close = () => open.set(null);
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <HStack>
          <Button label={copy.drawer.open} variant="outline" onPress={() => open.set("right")} />
          <Button label={copy.drawer.nav_open} variant="outline" onPress={() => open.set("left")} />
          <Button label={copy.sheet.open} variant="outline" onPress={() => open.set("bottom")} />
        </HStack>
      </Section>
      <Drawer open={open() === "right"} title={copy.drawer.title} close={copy.drawer.close_a11y} onClose={close}>
        <View class="gap-3">
          {ROWS.map((row, i) => (
            <View class="flex-row justify-between gap-4">
              <Text class="text-sm text-muted-foreground">{row}</Text>
              <Text class="text-sm text-foreground">{VALUES[i]}</Text>
            </View>
          ))}
        </View>
        <View class="mt-auto gap-2">
          <Button label={copy.drawer.action} onPress={close} />
          <Button label={copy.drawer.logs} variant="outline" onPress={close} />
        </View>
      </Drawer>
      <Drawer open={open() === "left"} title={copy.drawer.nav_title} close={copy.drawer.close_a11y} variant="left" onClose={close}>
        <View class="-mx-2 gap-1">
          {PAGES.map((name, i) => (
            <NavItem
              label={name}
              glyph={GLYPHS[i]}
              current={page() === i}
              onPress={() => {
                page.set(i);
                close();
              }}
            />
          ))}
        </View>
      </Drawer>
      <Drawer open={open() === "bottom"} title={copy.sheet.title} close={copy.drawer.close_a11y} grabber={copy.sheet.grabber_a11y} variant="bottom" onClose={close}>
        <Text class="text-sm text-muted-foreground">{copy.sheet.body}</Text>
        <TextField label={copy.sheet.email} placeholder={copy.sheet.email_placeholder} variant="email" />
        <Select label={copy.sheet.role} items={ROLES} value={ROLES[1].value} />
        <Button label={copy.sheet.send} onPress={close} />
      </Drawer>
    </View>
  );
}
