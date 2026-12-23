import { View } from "nsh";
import { ButtonGroup } from "ely/shadcn";
import { copy } from "../copy/buttons";
import { Section } from "../section";

const ITEMS = [copy.group.redeploy, copy.group.promote, copy.group.rollback];

/** 0004 ButtonGroup: joined buttons, each its own action. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-4">
          <ButtonGroup items={ITEMS} label={copy.group.label} />
          <ButtonGroup items={ITEMS} label={copy.group.label} variant="secondary" />
          <ButtonGroup items={ITEMS} label={copy.group.label} variant="primary" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-center gap-4">
          <ButtonGroup items={ITEMS} label={copy.group.label} size="small" />
          <ButtonGroup items={ITEMS} label={copy.group.label} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <ButtonGroup items={ITEMS} label={copy.group.label} disabled />
      </Section>
    </View>
  );
}
