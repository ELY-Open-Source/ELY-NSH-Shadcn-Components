import { Text, View } from "nsh";
import { NotificationCenter } from "ely/shadcn";
import { copy } from "../copy/overlays";
import { Section } from "../section";

const ITEMS = copy.notifcenter.items.split(" | ").map((item) => item.split(" / "));
const ACTIONS = [copy.notifcenter.mark_all, copy.notifcenter.clear];

/** 0191 NotificationCenter: a bell in the bar of an app, and the same list in the page. */
export function Demo() {
  const center = (variant?: "inline") => (
    <NotificationCenter label={copy.notifcenter.label} open={copy.notifcenter.open_a11y} title={copy.notifcenter.title} actions={ACTIONS} empty={copy.notifcenter.empty} items={ITEMS} variant={variant} />
  );
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-xl flex-row items-center justify-between rounded-xl border border-border px-4 py-3">
          <Text class="text-sm font-medium text-foreground">acme-web</Text>
          {center()}
        </View>
      </Section>
      <Section title={copy.notifcenter.title}>
        <View class="w-full max-w-md">{center("inline")}</View>
      </Section>
    </View>
  );
}
