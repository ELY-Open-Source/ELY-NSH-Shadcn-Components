import { View } from "nsh";
import { IconButton, WindowControls, WindowTitleBar } from "ely/shadcn";
import { copy } from "../copy/desktop";
import { Section } from "../section";

const c = copy.wincontrols;
const CONTROLS = [c.minimize_a11y, c.maximize_a11y, c.restore_a11y, c.close_a11y];

/** 0283 WindowTitleBar: dragging the bar moves the window; the buttons in it still take their presses. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <View class="overflow-hidden rounded-lg border border-border">
            <WindowTitleBar title="Acme Console" document="acme-web/config.json" edited={copy.window.edited}>
              <IconButton glyph="search" label={copy.window.search_a11y} variant="ghost" size="small" />
              <WindowControls labels={CONTROLS} />
            </WindowTitleBar>
            <View class="h-24 bg-card" />
          </View>
          <View class="overflow-hidden rounded-lg border border-border">
            <WindowTitleBar title="Acme Console" document="acme-web/config.json" variant="centered">
              <View class="pr-2">
                <IconButton glyph="search" label={copy.window.search_a11y} variant="ghost" size="small" />
              </View>
            </WindowTitleBar>
            <View class="h-24 bg-card" />
          </View>
        </View>
      </Section>
    </View>
  );
}
