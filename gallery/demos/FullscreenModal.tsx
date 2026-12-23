import { signal, Text, View } from "nsh";
import { Button, FullscreenModal } from "ely/shadcn";
import { copy } from "../copy/overlays";
import { Section } from "../section";

/** 0189 FullscreenModal: it slides up over the whole screen; save or close brings the page back. */
export function Demo() {
  const open = signal<"" | "card" | "ink">("");
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-3">
          <Button label={copy.fullscreen.open} variant="default" onPress={() => open.set("card")} />
          <Button label={copy.fullscreen.open} variant="outline" onPress={() => open.set("ink")} />
        </View>
      </Section>
      <FullscreenModal open={open() !== ""} title={copy.fullscreen.title} close={copy.fullscreen.close_a11y} action={copy.fullscreen.action} variant={open() === "ink" ? "ink" : undefined} onAction={() => open.set("")} onClose={() => open.set("")}>
        <Text class="text-sm text-foreground">{copy.fullscreen.body}</Text>
      </FullscreenModal>
    </View>
  );
}
