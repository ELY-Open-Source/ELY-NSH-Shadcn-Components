import { Text, View } from "nsh";
import { Menu } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const DEPLOYMENT = copy.menu_list.deployment_items.split(" | ");
const PROJECT = copy.menu_list.project_items.split(" | ");
const CONTEXT = copy.context.items.split(" | ");
const [, , ROLL_BACK] = DEPLOYMENT;
const [, , DELETE_PROJECT] = PROJECT;
const [, , , , DELETE_DEPLOYMENT] = CONTEXT;

/** 0167 Menu, with 0169 ContextMenu as its context variant: the actions on a deployment behind a button, or on a right click. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <View class="w-full max-w-lg flex-row items-center gap-4 rounded-xl border border-border bg-card p-4">
          <View class="flex-1 gap-0.5">
            <Text class="text-sm font-medium text-foreground">acme-web</Text>
            <Text class="text-sm text-muted-foreground">{copy.menu_list.status}</Text>
          </View>
          <Menu
            label={copy.menu_list.label}
            trigger={copy.menu_list.trigger}
            groups={copy.menu_list.groups.split(" | ")}
            items={[DEPLOYMENT, PROJECT]}
            shortcuts={[["⌘R", "⇧⌘P", "", "⌘C"], ["⌘,", "", "⌘⌫"]]}
            disabled={[ROLL_BACK]}
            danger={[DELETE_PROJECT]}
          />
        </View>
      </Section>
      <Section title={copy.looks.context}>
        <View class="w-full max-w-lg">
          <Menu
            label={copy.context.label}
            trigger={copy.context.target}
            items={[CONTEXT.slice(0, 4), CONTEXT.slice(4)]}
            shortcuts={[["↵", "L", "⌘C", "⌘R"], ["⌘⌫"]]}
            danger={[DELETE_DEPLOYMENT]}
            variant="context"
          />
        </View>
      </Section>
    </View>
  );
}
