import { signal, View } from "nsh";
import { Indicator } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/feedback";
import { Section } from "../section";

/** 0084 Indicator: each press raises the count and the mark springs; past the most it shows a plus. */
export function Demo() {
  const n = signal(3);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <HStack>
          <Indicator label={copy.indicator.target} count={n()} announce={copy.indicator.label} onPress={() => n.set(n() + 1)} />
          <Indicator label={copy.indicator.target} count={n()} announce={copy.indicator.label} variant="dot" onPress={() => n.set(0)} />
        </HStack>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <Indicator label={copy.indicator.target} count={120} announce={copy.indicator.label} size="small" />
          <Indicator label={copy.indicator.target} count={7} announce={copy.indicator.label} size="large" />
        </HStack>
      </Section>
    </View>
  );
}
