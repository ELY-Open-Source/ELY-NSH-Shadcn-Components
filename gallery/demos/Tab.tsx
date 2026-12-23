import { signal, Text, View } from "nsh";
import { Tab } from "ely/shadcn";
import { copy } from "../copy/links";
import { Section } from "../section";

const TABS = copy.tabs.items.split(" | ");
const BODIES = copy.tabs.bodies.split(" | ");

/** 0113 Tab: raised off a muted track, or underlined; the app lays out the row and its panel. */
export function Demo() {
  const on = signal(0);
  const row = (look: "default" | "line") => (
    <View class={look === "line" ? "flex-row gap-2 border-b border-border" : "flex-row self-start rounded-lg bg-muted p-1"} role="tablist" accessibilityLabel={copy.tabs.label}>
      {TABS.map((name, i) => (
        <Tab label={name} variant={look} selected={on() === i} onPress={() => on.set(i)} />
      ))}
    </View>
  );
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {row("default")}
          <View class="gap-3">
            {row("line")}
            <Text class="text-sm text-muted-foreground">{BODIES[on()]}</Text>
          </View>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-center gap-4">
          {(["small", "default", "large"] as const).map((size) => (
            <View class="flex-row rounded-lg bg-muted p-1" role="tablist" accessibilityLabel={copy.tabs.label}>
              <Tab label={TABS[0]} size={size} selected />
              <Tab label={TABS[1]} size={size} />
            </View>
          ))}
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="flex-row self-start rounded-lg bg-muted p-1" role="tablist" accessibilityLabel={copy.tabs.label}>
          <Tab label={TABS[0]} selected />
          <Tab label={TABS[1]} />
          <Tab label={TABS[2]} disabled />
        </View>
      </Section>
    </View>
  );
}
