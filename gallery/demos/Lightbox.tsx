import { signal, View } from "nsh";
import { Button, Lightbox } from "ely/shadcn";
import take1 from "../assets/take1.png?url";
import take2 from "../assets/take2.png?url";
import take3 from "../assets/take3.png?url";
import { copy } from "../copy/overlays";
import { Section } from "../section";

const CAPTIONS = copy.lightbox.captions.split(" | ");
const CONTROLS = [copy.lightbox.prev_a11y, copy.lightbox.next_a11y, copy.lightbox.close_a11y];

/** 0188 Lightbox: each picture slides in from the side it was stepped from; the arrow keys step too. */
export function Demo() {
  const open = signal<"" | "ink" | "hatch">("");
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-3">
          <Button label={copy.lightbox.open} variant="primary" onPress={() => open.set("ink")} />
          <Button label={copy.lightbox.open} variant="outline" onPress={() => open.set("hatch")} />
        </View>
      </Section>
      <Lightbox open={open() !== ""} images={[take1, take2, take3]} captions={CAPTIONS} controls={CONTROLS} counter={copy.lightbox.counter} variant={open() === "hatch" ? "hatch" : undefined} onClose={() => open.set("")} />
    </View>
  );
}
