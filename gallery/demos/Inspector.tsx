import { View } from "nsh";
import { Inspector } from "ely/shadcn";
import { copy } from "../copy/desktop";
import { Section } from "../section";

const i = copy.inspector;

/** 0289 Inspector: a section's chevron turns as its cells drop in; a committed cell flashes its red rule; no selection shows a hatched plate. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <Inspector label={i.label} sections={i.sections.split(" | ")} counts={[4, 2, 2]} fields={i.fields.split(" | ")} values={i.values.split(" | ")} empty={i.empty} />
          <Inspector label={i.label} sections={i.sections.split(" | ")} counts={[4, 2, 2]} fields={i.fields.split(" | ")} values={i.values.split(" | ")} empty={i.empty} variant="flush" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <Inspector label={i.label} empty={i.empty} />
      </Section>
    </View>
  );
}
