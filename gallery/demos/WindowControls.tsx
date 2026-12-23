import { View } from "nsh";
import { WindowControls } from "ely/shadcn";
import { copy } from "../copy/desktop";
import { Section } from "../section";

const k = copy.wincontrols;
const KEYS = [k.minimize_a11y, k.maximize_a11y, k.restore_a11y, k.close_a11y];

/** 0284 WindowControls: the system hit-tests the keys as its own; maximize turns into restore; the lamps show their glyphs as the pointer arrives. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap items-center gap-6">
          <WindowControls labels={KEYS} />
          <WindowControls labels={KEYS} variant="lamps" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-center gap-6">
          <WindowControls labels={KEYS} size="small" />
          <WindowControls labels={KEYS} size="large" />
        </View>
      </Section>
    </View>
  );
}
