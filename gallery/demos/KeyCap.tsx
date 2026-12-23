import { signal, View } from "nsh";
import { KeyCap } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/buttons";
import { Section } from "../section";

const KEYS = [
  [copy.keycap.esc, undefined],
  [copy.keycap.command, "command"],
  [copy.keycap.shift, "shift"],
  [copy.keycap.option, "option"],
  [copy.keycap.enter, "enter"],
  [copy.keycap.space, undefined],
] as const;

/** 0011 KeyCap: keys that sink as they are pressed; each stays filled while it is locked on. */
export function Demo() {
  const locked = signal<string[]>([copy.keycap.command]);
  const press = (key: string) => locked.set(locked().includes(key) ? locked().filter((k) => k !== key) : [...locked(), key]);
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <HStack>
          {KEYS.map(([legend, glyph]) => (
            <KeyCap label={legend} glyph={glyph} variant={locked().includes(legend) ? "primary" : "outline"} onPress={() => press(legend)} />
          ))}
        </HStack>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <KeyCap label="K" size="small" />
          <KeyCap label="K" />
          <KeyCap label="K" size="large" />
        </HStack>
      </Section>
    </View>
  );
}
