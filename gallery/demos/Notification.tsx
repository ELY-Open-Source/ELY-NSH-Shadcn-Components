import { signal, View } from "nsh";
import { Button, Notification } from "ely/shadcn";
import { copy } from "../copy/overlays";
import { Section } from "../section";

const FAILED = { title: copy.notification.title, body: copy.notification.body, time: copy.notification.time };
const VERIFIED = { title: copy.notification.read_title, body: copy.notification.read_body, time: copy.notification.read_time };
const ACTIONS = [copy.notification.action, copy.notification.secondary];

/** 0190 Notification: one that waits for an answer and one that was read, as cards and as the rows of a list. */
export function Demo() {
  const unread = signal(true);
  const closed = signal<string[]>([]);
  const close = (name: string) => closed.set([...closed(), name]);
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-md items-start gap-3">
          {closed().includes("failed") ? null : (
            <Notification
              {...FAILED}
              actions={ACTIONS}
              dismiss={copy.notification.dismiss_a11y}
              unread={copy.notification.unread_a11y}
              lit={unread()}
              onAction={() => unread.set(false)}
              onDismiss={() => close("failed")}
            />
          )}
          {closed().includes("verified") ? null : <Notification {...VERIFIED} dismiss={copy.notification.dismiss_a11y} onDismiss={() => close("verified")} />}
          {closed().length ? <Button label={copy.notification.restore} variant="outline" size="small" onPress={() => closed.set([])} /> : null}
        </View>
      </Section>
      <Section title={copy.notifcenter.title}>
        <View class="w-full max-w-md rounded-xl border border-border">
          <Notification {...FAILED} unread={copy.notification.unread_a11y} lit variant="row" />
          <Notification {...VERIFIED} variant="row" />
        </View>
      </Section>
    </View>
  );
}
