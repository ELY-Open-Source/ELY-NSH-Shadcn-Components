import { signal, View } from "nsh";
import { Alert } from "ely/shadcn";
import { copy } from "../copy/feedback";
import { Section } from "../section";

const KINDS = ["info", "success", "warning", "danger"] as const;

/** 0081 Alert: each rail grows down as the banner mounts; dismiss removes it. */
export function Demo() {
  const shown = signal<readonly string[]>(KINDS);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-3">
          {KINDS.filter((k) => shown().includes(k)).map((k) => (
            <Alert
              title={copy.alert[`${k}_title`]}
              body={copy.alert[`${k}_body`]}
              action={k === "info" ? "" : copy.alert.action}
              dismiss={copy.alert.dismiss}
              variant={k}
              onDismiss={() => shown.set(shown().filter((x) => x !== k))}
            />
          ))}
        </View>
      </Section>
    </View>
  );
}
