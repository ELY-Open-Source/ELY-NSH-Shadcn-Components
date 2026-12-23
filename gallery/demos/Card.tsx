import { View } from "nsh";
import { Card, Tag } from "ely/shadcn";
import { copy } from "../copy/layout";
import { Section } from "../section";

/** 0109 Card: hover a card to pull the corner brackets in; its key reports the action. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6 px-2">
          <Card title={copy.module.title} body={copy.module.body} meta={copy.module.meta} action={copy.module.action} />
          <Card title={copy.module.title} body={copy.module.body} meta={copy.module.meta} action={copy.module.action} variant="muted" />
          <Card title={copy.module.title} body={copy.module.body} variant="primary">
            <Tag label={copy.module.meta} />
          </Card>
        </View>
      </Section>
    </View>
  );
}
