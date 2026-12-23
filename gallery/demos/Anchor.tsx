import { signal, Text, View } from "nsh";
import { Anchor } from "ely/shadcn";
import { copy } from "../copy/links";
import { Section } from "../section";

const SECTIONS = copy.anchors.items.split(" | ");
const BODIES = copy.anchors.bodies.split(" | ");

/** 0116 Anchor: the section in view extends its tick into a vermilion pointer; hover reaches half way. */
export function Demo() {
  const at = signal(0);
  const list = (variant?: "index") => (
    <View class="gap-1">
      <Text class="font-mono text-xs text-muted-foreground pb-2">{copy.anchors.heading}</Text>
      {SECTIONS.map((name, i) => (
        <Anchor label={name} jump={copy.anchors.jump} index={i + 1} current={at() === i} variant={variant} onPress={() => at.set(i)} />
      ))}
    </View>
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="flex-row gap-8 flex-wrap">
          {list()}
          {list("index")}
        </View>
      </Section>
      <Text class="font-mono text-xs text-foreground border-l-2 border-accent pl-3">{BODIES[at()]}</Text>
    </View>
  );
}
