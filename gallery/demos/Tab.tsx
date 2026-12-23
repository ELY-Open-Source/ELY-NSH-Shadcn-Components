import { signal, Text, View } from "nsh";
import { Tab } from "ely/shadcn";
import { copy } from "../copy/links";
import { Section } from "../section";

const TABS = copy.tabs.items.split(" | ");
const BODIES = copy.tabs.bodies.split(" | ");
const LOOKS = ["underline", "folder", "block"] as const;

/** 0113 Tab: the underline draws out, the folder tab rises into its panel, the block fills up behind the label. */
export function Demo() {
  const on = signal(0);
  return (
    <View class="gap-6">
      {LOOKS.map((look) => (
        <Section title={look.toUpperCase()}>
          <View>
            <View class="flex-row border-b border-border" role="tablist" accessibilityLabel={copy.tabs.label}>
              {TABS.map((name, i) => (
                <Tab label={name} variant={look} selected={on() === i} onPress={() => on.set(i)} />
              ))}
            </View>
            <Text class="font-mono text-xs text-foreground p-3">{BODIES[on()]}</Text>
          </View>
        </Section>
      ))}
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap">
          <Tab label={TABS[0]} size="small" selected />
          <Tab label={TABS[1]} size="large" />
          <Tab label={TABS[2]} disabled />
        </View>
      </Section>
    </View>
  );
}
