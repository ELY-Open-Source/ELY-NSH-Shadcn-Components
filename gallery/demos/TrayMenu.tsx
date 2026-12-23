import { View } from "nsh";
import { TrayMenu } from "ely/shadcn";
import { copy } from "../copy/desktop";
import { Section } from "../section";

const ITEMS = copy.tray.items.split(" | ");

/** 0290 TrayMenu: on the desktops the system tray carries the same status and actions. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap items-start gap-6">
          <TrayMenu label={copy.tray.trigger_a11y} tooltip="Acme Console" title={copy.tray.title} items={ITEMS} />
          <TrayMenu label={copy.tray.trigger_a11y} tooltip="Acme Console" title={copy.tray.title} items={ITEMS} variant="icon" />
        </View>
      </Section>
    </View>
  );
}
