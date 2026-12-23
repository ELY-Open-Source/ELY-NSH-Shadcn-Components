import { signal, Text, View } from "nsh";
import { Anchor } from "ely/shadcn";
import { copy } from "../copy/links";
import { Section } from "../section";

const SECTIONS = copy.anchors.items.split(" | ");
const BODIES = copy.anchors.bodies.split(" | ");

/** 0116 Anchor: the sections of a page, the one in view marked on the rule. */
export function Demo() {
  const at = signal(1);
  const list = (variant?: "index") => (
    <View class="gap-2">
      <Text class="text-sm font-medium text-foreground">{copy.anchors.heading}</Text>
      <View>
        {SECTIONS.map((name, i) => (
          <Anchor label={name} jump={copy.anchors.jump} index={i + 1} current={at() === i} variant={variant} onPress={() => at.set(i)} />
        ))}
      </View>
    </View>
  );
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-12">
          {list()}
          {list("index")}
        </View>
      </Section>
      <View class="w-full max-w-lg gap-2 border-t border-border pt-6">
        <Text class="text-lg font-semibold text-foreground">{SECTIONS[at()]}</Text>
        <Text class="text-sm text-muted-foreground">{BODIES[at()]}</Text>
      </View>
    </View>
  );
}
