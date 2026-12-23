import { signal, Text, View } from "nsh";
import { KeyCap } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy, fill } from "../copy/buttons";
import { Section } from "../section";

const KEYS = [
  [copy.keycap.esc, undefined],
  [copy.keycap.cmd, "command"],
  [copy.keycap.shift, "shift"],
  [copy.keycap.opt, "option"],
  [copy.keycap.enter, "enter"],
  [copy.keycap.rec, "record"],
  [copy.keycap.play, "play"],
] as const;

/** 0011 KeyCap: legends over glyphs, at least square. */
export function Demo() {
  const last = signal("-");
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-2">
          {KEYS.map(([legend, glyph]) => (
            <KeyCap label={legend} glyph={glyph} onPress={() => last.set(legend)} />
          ))}
          <KeyCap label={copy.keycap.space} variant="primary" onPress={() => last.set(copy.keycap.space)} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <KeyCap label={copy.keycap.r} size="small" onPress={() => last.set(copy.keycap.r)} />
          <KeyCap label={copy.keycap.s} onPress={() => last.set(copy.keycap.s)} />
          <KeyCap label={copy.keycap.plus} size="large" onPress={() => last.set(copy.keycap.plus)} />
        </HStack>
      </Section>
      <Section title={copy.sections.states}>
        <Text class="font-mono text-xs text-foreground">{fill(copy.keycap.last, { key: last() })}</Text>
      </Section>
    </View>
  );
}
