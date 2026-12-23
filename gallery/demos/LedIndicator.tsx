import { signal, View } from "nsh";
import { Button, LedIndicator } from "ely/shadcn";
import { copy } from "../copy/feedback";
import { Section } from "../section";

/** 0085 LedIndicator: the lamps on the front of a server. */
export function Demo() {
  const fault = signal(false);
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="items-start gap-4">
          <View class="flex-row gap-8 rounded-lg border border-border bg-card px-6 py-4">
            <LedIndicator label={copy.led.power} lit on={copy.led.on} off={copy.led.off} />
            <LedIndicator label={copy.led.link} lit={!fault()} on={copy.led.on} off={copy.led.off} />
            <LedIndicator label={copy.led.disk} lit on={copy.led.on} off={copy.led.off} variant="primary" />
            <LedIndicator label={copy.led.fault} lit={fault()} on={copy.led.on} off={copy.led.off} variant="destructive" />
          </View>
          <Button label={copy.led.toggle} variant="outline" size="small" onPress={() => fault.set(!fault())} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row items-end gap-8">
          <LedIndicator label={copy.led.power} lit on={copy.led.on} off={copy.led.off} size="small" />
          <LedIndicator label={copy.led.power} lit on={copy.led.on} off={copy.led.off} />
          <LedIndicator label={copy.led.power} lit on={copy.led.on} off={copy.led.off} size="large" />
        </View>
      </Section>
    </View>
  );
}
