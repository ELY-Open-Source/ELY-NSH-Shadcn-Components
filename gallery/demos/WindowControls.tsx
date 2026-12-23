import { View } from "nsh";
import { WindowControls } from "ely/shadcn";
import { copy } from "../copy/desktop";
import { Section } from "../section";

const c = copy.wincontrols;
const CONTROLS = [c.minimize_a11y, c.maximize_a11y, c.restore_a11y, c.close_a11y];

/** 0284 WindowControls: Windows' buttons and the Mac's lights; maximize turns into restore. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap items-center gap-10">
          <WindowControls labels={CONTROLS} />
          <WindowControls labels={CONTROLS} variant="mac" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-center gap-10">
          <WindowControls labels={CONTROLS} size="small" />
          <WindowControls labels={CONTROLS} size="large" />
          <WindowControls labels={CONTROLS} variant="mac" size="small" />
          <WindowControls labels={CONTROLS} variant="mac" size="large" />
        </View>
      </Section>
    </View>
  );
}
