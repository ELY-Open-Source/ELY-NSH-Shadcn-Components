import { View } from "nsh";
import { ModuleRack } from "ely/shadcn";
import { copy } from "../copy/panels";
import { Section } from "../section";

const s = copy.rack;
const MODULES = s.modules.split(" | ");
const WIDTHS = [12, 10, 8, 8, 6, 14];
const LABELS = [s.hp, s.free, s.module_a11y];

/** 0354 ModuleRack: drag a module; it lifts, the others slide aside, and the free space counts down. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <ModuleRack label={s.label} modules={MODULES} values={WIDTHS} labels={LABELS} />
          <ModuleRack label={s.label} modules={MODULES} values={WIDTHS} labels={LABELS} variant="ink" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <ModuleRack label={s.label} modules={MODULES.slice(0, 3)} values={WIDTHS.slice(0, 3)} total={42} labels={LABELS} size="small" />
          <ModuleRack label={s.label} modules={MODULES} values={WIDTHS} total={104} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
