import { View } from "nsh";
import { Kbd } from "ely/shadcn";
import { copy } from "../copy/typography";
import { Section } from "../section";

const KEYS = copy.kbd.keys.split(" | ");

/** 0065 Kbd: flat hairline caps joined by plus marks, then the action. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <Kbd keys={KEYS} action={copy.kbd.action} />
          <Kbd keys={KEYS} action={copy.kbd.action} variant="default" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <Kbd keys={KEYS} size="small" />
          <Kbd keys={KEYS} size="large" />
        </View>
      </Section>
    </View>
  );
}
