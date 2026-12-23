import { Text, View } from "nsh";
import { Panel } from "ely/shadcn";
import { copy } from "../copy/layout";
import { Section } from "../section";

/** 0108 Panel: the header rule draws across and the status LED breathes. */
export function Demo() {
  const body = () => <Text class="font-mono text-xs text-foreground">{copy.panel.body}</Text>;
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <Panel title={copy.panel.title} meta={copy.panel.meta}>{body()}</Panel>
          <Panel title={copy.panel.title} meta={copy.panel.meta} variant="ink">{body()}</Panel>
          <Panel title={copy.panel.title} variant="inset">{body()}</Panel>
        </View>
      </Section>
    </View>
  );
}
