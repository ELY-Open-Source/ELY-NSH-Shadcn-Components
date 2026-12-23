import { View } from "nsh";
import { TrayMenu } from "ely/shadcn";
import { copy } from "../copy/desktop";
import { Section } from "../section";

const t = copy.tray;

/** 0290 TrayMenu: on the desktops the system tray carries the readout and the same actions; the lamp breathes until the menu opens. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap items-start gap-6">
          <TrayMenu label={t.trigger_a11y} tooltip={t.tooltip} title={t.title} items={t.items.split(" | ")} />
          <TrayMenu label={t.trigger_a11y} tooltip={t.tooltip} title={t.title} items={t.items.split(" | ")} variant="key" />
        </View>
      </Section>
    </View>
  );
}
