import { signal, View } from "nsh";
import { Button, Countdown } from "ely/shadcn";
import { copy } from "../copy/datetime";
import { Section } from "../section";

const UNITS = copy.countdown.units.split(" | ");
const SPAN = ((2 * 24 + 3) * 60 + 4) * 60_000 + 30_000;

/** 0210 Countdown: each changed number rolls down into its key; the last minute lights the seconds vermilion; zero stamps the done line. */
export function Demo() {
  const target = signal(Date.now() + SPAN);
  const soon = signal(Date.now() + 65_000);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4 items-start">
          <Countdown label={copy.countdown.label} target={target()} units={UNITS} done={copy.countdown.done} />
          <Countdown label={copy.countdown.label} target={soon()} units={UNITS} done={copy.countdown.done} variant="inline" />
          <Button label={copy.countdown.restart} variant="outline" onPress={() => { target.set(Date.now() + SPAN); soon.set(Date.now() + 65_000); }} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <Countdown label={copy.countdown.label} target={target()} units={UNITS} done={copy.countdown.done} size="small" />
          <Countdown label={copy.countdown.label} target={target()} units={UNITS} done={copy.countdown.done} size="large" />
        </View>
      </Section>
    </View>
  );
}
