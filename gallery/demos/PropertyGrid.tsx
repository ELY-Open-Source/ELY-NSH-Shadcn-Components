import { View } from "nsh";
import { PropertyGrid } from "ely/shadcn";
import { copy } from "../copy/data";
import { Section } from "../section";

const GROUPS = copy.propgrid.groups.split(" | ");
const PROPERTIES = copy.propgrid.properties.split(" | ");
const VALUES = copy.propgrid.values.split(" | ");
const MEMBERS = PROPERTIES.map((_, i) => (i < 3 ? 0 : 1));

/** 0149 PropertyGrid: a changed value gains a vermilion tick and a reset key. */
export function Demo() {
  const grid = (variant?: "bare") => (
    <PropertyGrid title={copy.propgrid.title} groups={GROUPS} members={MEMBERS} properties={PROPERTIES} values={VALUES} placeholder={copy.propgrid.search_placeholder} reset={copy.propgrid.reset_a11y} variant={variant} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {grid()}
          {grid("bare")}
        </View>
      </Section>
    </View>
  );
}
