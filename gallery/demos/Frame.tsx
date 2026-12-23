import { Text, View } from "nsh";
import { Frame } from "ely/shadcn";
import { copy } from "../copy/layout";
import { Section } from "../section";

/** 0110 Frame: the corner brackets slide in and the tag settles into the top edge; the ruler look ticks two edges. */
export function Demo() {
  const body = () => <Text class="font-mono text-xs text-foreground">{copy.frame2.body}</Text>;
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-8 p-4">
          <Frame tag={copy.frame2.tag}>{body()}</Frame>
          <Frame tag={copy.frame2.tag} variant="ruler">{body()}</Frame>
        </View>
      </Section>
    </View>
  );
}
