import { View } from "nsh";
import { ListBox } from "ely/shadcn";
import { copy } from "../copy/selection";
import { Section } from "../section";

const GROUPS = copy.listbox.groups.split(" | ");
const BRANCHES = ["main", "feat/checkout", "fix/webhook-retries", "chore/node-24", "feat/old-billing", "docs/quickstart"].map((title, i) => ({
  value: title,
  title,
  group: GROUPS[i < 4 ? 0 : 1],
}));
const RECENT = BRANCHES.slice(0, 3).map(({ value, title }) => ({ value, title }));

/** 0035 ListBox: a list of options that stays open; arrows and typing move the choice. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap items-start gap-6">
          <View class="w-full max-w-xs">
            <ListBox label={copy.listbox.label} items={BRANCHES} value="main" />
          </View>
          <View class="w-full max-w-xs">
            <ListBox label={copy.listbox.label} items={RECENT} value="feat/checkout" variant="ghost" />
          </View>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-start gap-6">
          <View class="w-48">
            <ListBox label={copy.size.small} items={RECENT} value="main" size="small" />
          </View>
          <View class="w-48">
            <ListBox label={copy.size.default} items={RECENT} value="main" />
          </View>
          <View class="w-48">
            <ListBox label={copy.size.large} items={RECENT} value="main" size="large" />
          </View>
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="w-full max-w-xs">
          <ListBox label={copy.listbox.label} items={RECENT} value="main" disabled />
        </View>
      </Section>
    </View>
  );
}
