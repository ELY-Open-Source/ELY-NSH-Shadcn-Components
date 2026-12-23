import { signal, Text, View } from "nsh";
import { Button, Drawer } from "ely/shadcn";
import { copy } from "../copy/overlays";
import { Section } from "../section";

const ROWS = copy.drawer.rows.split(" | ");
const VALUES = copy.drawer.values.split(" | ");

/** 0183 Drawer: the panel slides in from its edge; the bottom look is the 0184 Sheet, resting at half height under its grab handle. */
export function Demo() {
  const side = signal<"right" | "left" | "bottom" | "">("");
  const close = () => side.set("");
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-3">
          <Button label={copy.drawer.open} variant="primary" onPress={() => side.set("right")} />
          <Button label={copy.drawer.open} variant="outline" onPress={() => side.set("left")} />
          <Button label={copy.sheet.open} variant="outline" onPress={() => side.set("bottom")} />
        </View>
      </Section>
      <Drawer open={side() === "right" || side() === "left"} title={copy.drawer.title} close={copy.drawer.close_a11y} variant={side() === "left" ? "left" : "right"} onClose={close}>
        {ROWS.map((row, i) => (
          <View class="flex-row justify-between border-b border-border py-2">
            <Text class="font-mono text-xs text-muted-foreground">{row}</Text>
            <Text class="font-mono text-xs text-foreground">{VALUES[i]}</Text>
          </View>
        ))}
        <Button label={copy.drawer.action} variant="primary" onPress={close} />
      </Drawer>
      <Drawer open={side() === "bottom"} title={copy.sheet.title} close={copy.drawer.close_a11y} grabber={copy.sheet.grabber_a11y} variant="bottom" onClose={close}>
        <Text class="text-sm text-foreground">{copy.sheet.body}</Text>
      </Drawer>
    </View>
  );
}
