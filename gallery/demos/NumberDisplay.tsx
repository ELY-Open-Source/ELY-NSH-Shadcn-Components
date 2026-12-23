import { cleanup, signal, View } from "nsh";
import { NumberDisplay } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/typography";
import { Section } from "../section";

/** 0070 NumberDisplay: digits roll like an odometer on each change; the delta look signs and colors it. */
export function Demo() {
  const level = signal(-12.4);
  const timer = setInterval(() => level.set(Math.round((Math.random() * -24 - 1) * 10) / 10), 1400);
  cleanup(() => clearInterval(timer));
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <HStack>
          <NumberDisplay value={level()} decimals={1} label={copy.numdisplay.label} unit={copy.numdisplay.unit} />
          <NumberDisplay value={level() + 12} decimals={1} label={copy.numdisplay.delta_label} unit={copy.numdisplay.unit} variant="delta" />
        </HStack>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <NumberDisplay value={level()} decimals={1} unit={copy.numdisplay.unit} size="small" />
          <NumberDisplay value={level()} decimals={1} unit={copy.numdisplay.unit} size="large" />
        </HStack>
      </Section>
    </View>
  );
}
