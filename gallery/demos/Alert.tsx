import { signal, View } from "nsh";
import { Alert, Button } from "ely/shadcn";
import { copy } from "../copy/feedback";
import { Section } from "../section";

const ALERTS = [
  { variant: "info", title: copy.alert.info_title, body: copy.alert.info_body },
  { variant: "success", title: copy.alert.success_title, body: copy.alert.success_body },
  { variant: "warning", title: copy.alert.warning_title, body: copy.alert.warning_body, action: copy.alert.upgrade },
  { variant: "destructive", title: copy.alert.error_title, body: copy.alert.error_body, action: copy.alert.logs },
] as const;

/** 0081 Alert: a notice of each severity; the app takes away the ones that are dismissed. */
export function Demo() {
  const closed = signal<string[]>([]);
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-xl items-start gap-4">
          {ALERTS.filter((alert) => !closed().includes(alert.variant)).map((alert) => (
            <Alert {...alert} dismiss={copy.alert.dismiss} onDismiss={() => closed.set([...closed(), alert.variant])} />
          ))}
          {closed().length ? <Button label={copy.alert.restore} variant="outline" size="small" onPress={() => closed.set([])} /> : null}
        </View>
      </Section>
    </View>
  );
}
