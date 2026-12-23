import { signal, View } from "nsh";
import { PullToRefresh } from "ely/shadcn";
import { copy } from "../copy/mobile";
import { Section } from "../section";

const p = copy.pull;
const LABELS = [p.pull, p.release, p.loading, p.done];

/** 0293 PullToRefresh: the pull fills the cells and flips the call at the mark; the cells step while it syncs and the sync time lights after. */
export function Demo() {
  const busy = signal(false);
  const at = signal("");
  const sync = () => {
    busy.set(true);
    setTimeout(() => {
      busy.set(false);
      at.set(new Date().toTimeString().slice(0, 8));
    }, 1200);
  };
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <PullToRefresh label={p.label} items={p.items.split(" | ")} labels={LABELS} loading={busy()} updated={at()} onRefresh={sync} />
          <PullToRefresh label={p.label} items={p.items.split(" | ")} labels={LABELS} loading={busy()} updated={at()} onRefresh={sync} variant="rule" />
        </View>
      </Section>
    </View>
  );
}
