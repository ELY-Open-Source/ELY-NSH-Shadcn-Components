import { View } from "nsh";
import { ModuleRack } from "ely/shadcn";
import { copy } from "../copy/panels";
import { copy as sequencing } from "../copy/sequencing";
import { Section } from "../section";

const s = copy.rack;
const { looks } = sequencing;
const MODULES = s.modules.split(" | ");
const WIDTHS = [12, 10, 10, 10, 8, 14];
const LABELS = [s.hp, s.free, s.module_a11y];

/** 0354 ModuleRack: drag a module; it lifts, the others slide aside, and the names turn upwards where they have no room. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={looks.outline}>
        <ModuleRack label={s.label} modules={MODULES} values={WIDTHS} labels={LABELS} />
      </Section>
      <Section title={looks.secondary}>
        <ModuleRack label={s.label} modules={MODULES} values={WIDTHS} labels={LABELS} variant="secondary" />
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <ModuleRack label={s.label} modules={MODULES.slice(0, 3)} values={WIDTHS.slice(0, 3)} total={42} labels={LABELS} size="small" />
          <ModuleRack label={s.label} modules={MODULES} values={WIDTHS} total={104} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
