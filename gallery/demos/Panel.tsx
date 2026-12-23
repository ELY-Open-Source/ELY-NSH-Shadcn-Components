import { Text, View } from "nsh";
import { Panel } from "ely/shadcn";
import { Grid } from "../../ely/aliases";
import { copy } from "../copy/layout";
import { Section } from "../section";

const NAMES = copy.panel.items.split(" | ");
const VALUES = ["acme-web.example.com", "main", "42 s"];

/** 0108 Panel: a card with a title row, plain, with a filled head, or as a quiet surface. */
export function Demo() {
  const facts = () =>
    NAMES.map((name, i) => (
      <View class="flex-row justify-between gap-4">
        <Text class="text-sm text-muted-foreground">{name}</Text>
        <Text class="shrink truncate text-sm text-foreground">{VALUES[i]}</Text>
      </View>
    ));
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <Grid size="large">
          <Panel title={copy.panel.title} meta={copy.panel.meta}>
            {facts()}
          </Panel>
          <Panel title={copy.panel.title} meta={copy.panel.meta} variant="filled">
            {facts()}
          </Panel>
          <Panel title={copy.panel.title} meta={copy.panel.meta} variant="muted">
            {facts()}
          </Panel>
        </Grid>
      </Section>
    </View>
  );
}
