import { View } from "nsh";
import { WindowControls, WindowTitleBar } from "ely/shadcn";
import { copy } from "../copy/desktop";
import { Section } from "../section";

const w = copy.window;
const k = copy.wincontrols;
const KEYS = [k.minimize_a11y, k.maximize_a11y, k.restore_a11y, k.close_a11y];

/** 0283 WindowTitleBar: dragging the bar moves the window; the words gray out while it is in the background; the unsaved mark slides in. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <WindowTitleBar title={w.title} document={w.document} edited={w.edited}>
            <WindowControls labels={KEYS} />
          </WindowTitleBar>
          <WindowTitleBar title={w.title} document={w.document} variant="centered">
            <WindowControls labels={KEYS} variant="lamps" />
          </WindowTitleBar>
        </View>
      </Section>
    </View>
  );
}
