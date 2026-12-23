import { signal, View } from "nsh";
import { Notification } from "ely/shadcn";
import { copy } from "../copy/overlays";
import { Section } from "../section";

const ACTIONS = [copy.notification.action, copy.notification.secondary];

/** 0190 Notification: it slides in; the unread lamp breathes until an action reads it. */
export function Demo() {
  const lit = signal(true);
  const note = (variant?: "row") => (
    <Notification title={copy.notification.title} body={copy.notification.body} time={copy.notification.time} actions={ACTIONS} dismiss={copy.notification.dismiss_a11y} unread={copy.notification.unread_a11y} lit={lit()} variant={variant} onAction={() => lit.set(false)} />
  );
  return (
    <View class="gap-6 w-full max-w-96">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          {note()}
          {note("row")}
        </View>
      </Section>
    </View>
  );
}
