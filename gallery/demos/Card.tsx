import { signal, Text, View } from "nsh";
import { Card } from "ely/shadcn";
import { Grid } from "../../ely/aliases";
import { copy } from "../copy/layout";
import { Section } from "../section";

const c = copy.card;
const DEPLOYMENT = ["main", "9f2c41e"];
const PREVIEWS = ["feat-search.acme-web.example.com", "fix-cache.acme-web.example.com"];

/** 0109 Card: a title, a line and an action, with room for content; quiet inside another surface, filled for the one that matters. */
export function Demo() {
  const [deployment, previews, upgraded] = [signal(false), signal(false), signal(false)];
  const line = (text: string) => <Text class="font-mono text-sm text-foreground">{text}</Text>;
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <Grid size="large">
          <Card title={c.title} body={c.body} meta={c.meta} action={c.action} onAction={() => deployment.set(!deployment())}>
            <View class="gap-1">
              {line("acme-web.example.com")}
              {deployment() ? DEPLOYMENT.map(line) : null}
            </View>
          </Card>
          <Card title={c.preview_title} body={c.preview_body} action={c.preview_action} variant="muted" onAction={() => previews.set(!previews())}>
            {previews() ? <View class="gap-1">{PREVIEWS.map(line)}</View> : null}
          </Card>
          <Card title={c.upgrade_title} body={c.upgrade_body} action={upgraded() ? "" : c.upgrade_action} variant="primary" onAction={() => upgraded.set(true)} />
        </Grid>
      </Section>
    </View>
  );
}
