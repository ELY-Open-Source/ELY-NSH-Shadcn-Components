import { signal, Text, View } from "nsh";
import { Button, Overlay } from "ely/shadcn";
import { copy } from "../copy/overlays";
import { Section } from "../section";

/** 0198 Overlay: the scrim covers only its region; the spinner turns until the cancel key lifts it. */
export function Demo() {
  const busy = signal<"" | "dim" | "hatch">("");
  const region = (variant?: "hatch") => (
    <Overlay open={busy() === (variant ?? "dim")} message={copy.overlay.message} detail={copy.overlay.detail} dismiss={copy.overlay.dismiss_a11y} variant={variant} onDismiss={() => busy.set("")}>
      <View class="w-80 h-48 border border-border p-4 gap-2">
        <Button label={copy.overlay.open} variant="default" onPress={() => busy.set(variant ?? "dim")} />
        <Text class="text-sm text-muted-foreground">{copy.overlay.detail}</Text>
      </View>
    </Overlay>
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-6">
          {region()}
          {region("hatch")}
        </View>
      </Section>
    </View>
  );
}
