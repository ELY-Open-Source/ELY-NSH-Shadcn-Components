import { View } from "nsh";
import { PropertyGrid } from "ely/shadcn";
import { copy } from "../copy/data";
import { Section } from "../section";

const GROUPS = copy.propgrid.groups.split(" | ");
const PROPERTIES = copy.propgrid.properties.split(" | ");
const LABELS = [copy.propgrid.reset_a11y, copy.propgrid.clear_a11y];
const MEMBERS = [0, 0, 0, 1, 1, 1];
const VALUES = ["Next.js", "npm run build", ".next", "22.x", "iad1", "1024 MB"];

/** 0149 PropertyGrid: type to filter the names, press a value to change it; a changed value gets a button that puts it back. */
export function Demo() {
  const settings = {
    title: copy.propgrid.title,
    groups: GROUPS,
    members: MEMBERS,
    properties: PROPERTIES,
    values: VALUES,
    placeholder: copy.propgrid.search_placeholder,
    labels: LABELS,
  };
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-10">
          <View class="w-full max-w-lg">
            <PropertyGrid {...settings} />
          </View>
          <View class="w-full max-w-80">
            <PropertyGrid {...settings} variant="bare" />
          </View>
        </View>
      </Section>
    </View>
  );
}
