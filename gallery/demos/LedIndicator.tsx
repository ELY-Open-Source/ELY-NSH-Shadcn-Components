import { signal, View } from "nsh";
import { Button, LedIndicator } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/feedback";
import { Section } from "../section";

/** 0085 LedIndicator: a lamp lights with a bloom ring that spreads once. */
export function Demo() {
  const lit = signal(true);
  const lamp = (label: string, variant?: "signal" | "ink", on = lit()) => <LedIndicator label={label} lit={on} on={copy.led.on} off={copy.led.off} variant={variant} />;
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4 items-start">
          <HStack>
            {lamp(copy.led.power, "signal")}
            {lamp(copy.led.sync, "ink")}
            {lamp(copy.led.clip)}
            {lamp(copy.led.midi, "signal", !lit())}
          </HStack>
          <Button label={copy.led.clip} variant="outline" onPress={() => lit.set(!lit())} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <LedIndicator label={copy.led.power} lit on={copy.led.on} off={copy.led.off} size="small" />
          <LedIndicator label={copy.led.power} lit on={copy.led.on} off={copy.led.off} size="large" />
        </HStack>
      </Section>
    </View>
  );
}
