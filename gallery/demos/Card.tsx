import { Text, View } from "nsh";
import { Card } from "ely/shadcn";
import { Grid } from "../../ely/aliases";
import { copy } from "../copy/layout";
import { Section } from "../section";

const c = copy.card;

/** 0109 Card: a title, a line and an action, with room for content; quiet inside another surface, filled for the one that matters. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <Grid size="large">
          <Card title={c.title} body={c.body} meta={c.meta} action={c.action}>
            <Text class="font-mono text-sm text-foreground">acme-web.example.com</Text>
          </Card>
          <Card title={c.preview_title} body={c.preview_body} action={c.preview_action} variant="muted" />
          <Card title={c.upgrade_title} body={c.upgrade_body} action={c.upgrade_action} variant="primary" />
        </Grid>
      </Section>
    </View>
  );
}
