import { signal, View } from "nsh";
import { ActivityLog } from "ely/shadcn";
import { copy } from "../copy/communication";
import { Section } from "../section";

const a = copy.activity;
const FILTERS = a.filters.split(" | ");
const LABELS = [...FILTERS, a.earlier, a.empty];
const ACTIONS = a.actions.split(" | ");
const ACTORS = ["Mira Tanaka", "Jonas Lind", "Devon Chen", "Ravi Patel", "Claire Vogel", "Sora Kato", "Mira Tanaka"];
const KINDS = [1, 2, 3, 1, 2, 3, 1].map((kind) => FILTERS[kind]);
const TIMES = ["09:50", "09:44", "09:38", "09:29", "09:15", "09:02", "08:48"];

/** 0279 ActivityLog: choose a kind to narrow it, load what came before. */
export function Demo() {
  const shown = signal(4);
  const last = signal(4);
  return (
    <View class="w-full max-w-xl gap-8">
      <Section title={copy.sections.variants}>
        <ActivityLog label={a.label} actors={ACTORS} actions={ACTIONS.slice(0, shown())} kinds={KINDS} times={TIMES} labels={shown() < ACTIONS.length ? LABELS : [...FILTERS, "", a.empty]} onEarlier={() => shown.set(ACTIONS.length)} />
      </Section>
      <Section title={copy.looks.compact}>
        <ActivityLog label={a.label} actors={ACTORS} actions={ACTIONS.slice(0, last())} kinds={KINDS} times={TIMES} labels={last() < ACTIONS.length ? LABELS : [...FILTERS, "", a.empty]} variant="compact" onEarlier={() => last.set(ACTIONS.length)} />
      </Section>
    </View>
  );
}
