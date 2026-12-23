import { View } from "nsh";
import { Toolbar } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const TOOLS = copy.toolbar.tools.split(" | ");
const GLYPHS = ["play", "stop", "record", "close", "copy", "plus", "arrowRight", "option"] as const;
const GROUPS = copy.toolbar.groups.split(" | ");
const MEMBERS = [0, 0, 0, 1, 1, 1, 1, 2];

/** 0175 Toolbar: the arrow keys walk the tools; a narrow bar folds the last ones into the more menu. */
export function Demo() {
  const bar = (variant?: "keys", size?: "small" | "large") => (
    <Toolbar label={copy.toolbar.label} tools={TOOLS} glyphs={[...GLYPHS]} groups={GROUPS} members={MEMBERS} more={copy.toolbar.more_a11y} variant={variant} size={size} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          {bar()}
          {bar("keys")}
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          {bar(undefined, "small")}
          {bar(undefined, "large")}
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="w-64">{bar()}</View>
      </Section>
    </View>
  );
}
