import { signal, Text, View } from "nsh";
import { Button, Dialog, TextField } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy, fill } from "../copy/overlays";
import { Section } from "../section";

const PROJECT = "acme-web";
const SIZES = [
  { size: "small", name: copy.size.small },
  { size: "default", name: copy.size.default },
  { size: "large", name: copy.size.large },
] as const;

/** 0181 Dialog: a short form in each of its widths, and a deletion to confirm. */
export function Demo() {
  const open = signal<"rename" | "delete" | null>(null);
  const size = signal<(typeof SIZES)[number]["size"]>("default");
  const close = () => open.set(null);
  const rename = (width: (typeof SIZES)[number]["size"]) => {
    size.set(width);
    open.set("rename");
  };
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <HStack>
          <Button label={copy.rename.open} variant="outline" onPress={() => rename("default")} />
          <Button label={copy.dialog.open} variant="destructive" onPress={() => open.set("delete")} />
        </HStack>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          {SIZES.map(({ size, name }) => (
            <Button label={name} variant="outline" onPress={() => rename(size)} />
          ))}
        </HStack>
      </Section>
      <Dialog open={open() === "rename"} title={copy.rename.title} size={size()} close={copy.popover.close_a11y} onClose={close}>
        <TextField label={copy.rename.label} value={PROJECT} hint={copy.rename.hint} />
        <View class="flex-row justify-end gap-2">
          <Button label={copy.dialog.cancel} variant="outline" onPress={close} />
          <Button label={copy.rename.save} onPress={close} />
        </View>
      </Dialog>
      <Dialog open={open() === "delete"} title={copy.dialog.title} variant="destructive" close={copy.popover.close_a11y} onClose={close}>
        <Text class="text-sm text-muted-foreground">{fill(copy.dialog.body, { id: PROJECT })}</Text>
        <View class="flex-row justify-end gap-2">
          <Button label={copy.dialog.cancel} variant="outline" onPress={close} />
          <Button label={copy.dialog.confirm} variant="destructive" onPress={close} />
        </View>
      </Dialog>
    </View>
  );
}
