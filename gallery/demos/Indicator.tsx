import { signal, View } from "nsh";
import { Indicator } from "ely/shadcn";
import { copy } from "../copy/feedback";
import { Section } from "../section";

/** 0084 Indicator: a count that springs up as it changes, or a dot; past the most it spells out, a plus. */
export function Demo() {
  const inbox = signal(3);
  const alerts = signal(1);
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-6">
          <Indicator label={copy.indicator.inbox} count={inbox()} announce={copy.indicator.unread} onPress={() => inbox.set(inbox() + 1)} />
          <Indicator label={copy.indicator.alerts} count={alerts()} announce={copy.indicator.unread} variant="dot" onPress={() => alerts.set(alerts() ? 0 : 1)} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-center gap-6">
          <Indicator label={copy.indicator.inbox} count={120} announce={copy.indicator.unread} size="small" />
          <Indicator label={copy.indicator.inbox} count={24} announce={copy.indicator.unread} />
          <Indicator label={copy.indicator.inbox} count={7} announce={copy.indicator.unread} size="large" />
        </View>
      </Section>
    </View>
  );
}
