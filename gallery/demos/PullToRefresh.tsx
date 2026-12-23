import { signal, Text, View } from "nsh";
import { PullToRefresh } from "ely/shadcn";
import { copy } from "../copy/mobile";
import { Section } from "../section";

const EVENTS = copy.pull.items.split(" | ");
const LABELS = [copy.pull.pull, copy.pull.release, copy.pull.loading, copy.pull.done];
const now = () => new Date().toTimeString().slice(0, 5);

/** 0293 PullToRefresh: pull the list down, or press F5 on it. */
export function Demo() {
  const phone = (variant?: "spinner") => {
    const busy = signal(false);
    const at = signal("09:41");
    const refresh = () => {
      busy.set(true);
      setTimeout(() => {
        busy.set(false);
        at.set(now());
      }, 1200);
    };
    return (
      <View class="h-112 w-full max-w-sm overflow-hidden rounded-xl border border-border bg-background">
        <View class="h-12 items-center justify-center border-b border-border">
          <Text class="font-semibold text-foreground">{copy.pull.label}</Text>
        </View>
        <View class="flex-1" accessibilityState={{ busy: busy() }}>
          <PullToRefresh label={copy.pull.label} items={EVENTS} labels={LABELS} loading={busy()} updated={at()} variant={variant} onRefresh={refresh} />
        </View>
      </View>
    );
  };
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {phone()}
          {phone("spinner")}
        </View>
      </Section>
    </View>
  );
}
