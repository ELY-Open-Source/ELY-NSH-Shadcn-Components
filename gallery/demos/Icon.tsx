import { Text, View } from "nsh";
import { Icon } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/media";
import { Section } from "../section";

const GLYPHS = [
  ["plus", copy.icon.plus],
  ["arrowRight", copy.icon.arrowRight],
  ["arrowUpRight", copy.icon.arrowUpRight],
  ["chevronDown", copy.icon.chevronDown],
  ["chevronUp", copy.icon.chevronUp],
  ["check", copy.icon.check],
  ["close", copy.icon.close],
  ["copy", copy.icon.copy],
  ["power", copy.icon.power],
  ["play", copy.icon.play],
  ["stop", copy.icon.stop],
  ["shift", copy.icon.shift],
  ["command", copy.icon.command],
  ["option", copy.icon.option],
  ["enter", copy.icon.enter],
  ["menu", copy.icon.menu],
] as const;

/** 0090 Icon: the glyph set on the 24 pt grid, its colors and sizes. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.icon.glyphs}>
        <View class="flex-row flex-wrap gap-4">
          {GLYPHS.map(([glyph, name]) => (
            <View class="items-center gap-1 w-20">
              <Icon glyph={glyph} label={name} />
              <Text class="font-mono text-xs text-muted-foreground">{name}</Text>
            </View>
          ))}
        </View>
      </Section>
      <Section title={copy.icon.colors}>
        <HStack>
          <Icon glyph="power" label={copy.icon.power} />
          <Icon glyph="power" label={copy.icon.power} variant="muted" />
          <Icon glyph="power" label={copy.icon.power} variant="primary" />
        </HStack>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <Icon glyph="arrowUpRight" label={copy.icon.arrowUpRight} size="small" />
          <Icon glyph="arrowUpRight" label={copy.icon.arrowUpRight} />
          <Icon glyph="arrowUpRight" label={copy.icon.arrowUpRight} size="large" />
        </HStack>
      </Section>
      <Section title={copy.icon.indicator}>
        <HStack>
          <Icon glyph="record" label={copy.icon.record} />
          <Text class="font-mono text-xs text-foreground">{copy.icon.record}</Text>
        </HStack>
      </Section>
    </View>
  );
}
