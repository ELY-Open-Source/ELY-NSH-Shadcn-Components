import { View } from "nsh";
import { Toolbar } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const TOOLS = copy.toolbar.tools.split(" | ");
const GLYPHS = ["play", "pause", "turn", "copy", "download", "link", "search", "expand"] as const;
const GROUPS = copy.toolbar.groups.split(" | ");
const MEMBERS = [0, 0, 0, 1, 1, 1, 2, 2];

/** 0175 Toolbar: the controls of a live log; what does not fit moves into the last button's menu. */
export function Demo() {
  const bar = (variant?: "outline", size?: "small" | "large") => (
    <Toolbar label={copy.toolbar.label} tools={TOOLS} glyphs={[...GLYPHS]} groups={GROUPS} members={MEMBERS} more={copy.toolbar.more_a11y} variant={variant} size={size} />
  );
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          {bar()}
          {bar("outline")}
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          {bar(undefined, "small")}
          {bar()}
          {bar(undefined, "large")}
        </View>
      </Section>
      <Section title={copy.looks.narrow}>
        <View class="w-60">{bar()}</View>
      </Section>
    </View>
  );
}
