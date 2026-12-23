import { signal, View } from "nsh";
import { InfiniteScroll } from "ely/shadcn";
import { copy, fill } from "../copy/mobile";
import { Section } from "../section";

const i = copy.infinite;
const LABELS = [i.loading, i.end, i.retry];
const PAGE = 30;
const LAST = 150;

/** 0296 InfiniteScroll: the foot steps its cells while rows load; the third load fails and offers retry; the end plate closes the log. */
export function Demo() {
  const count = signal(PAGE);
  const loading = signal(false);
  const error = signal("");
  const loads = signal(0);
  const range = () => Array.from({ length: count() }, (_, n) => n + 1);
  const more = () => {
    loading.set(true);
    setTimeout(() => {
      loading.set(false);
      loads.set(loads() + 1);
      if (loads() === 2) error.set(i.failed);
      else count.set(Math.min(LAST, count() + PAGE));
    }, 600);
  };
  const retry = () => {
    error.set("");
    loads.set(loads() + 1);
    more();
  };
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <InfiniteScroll label={i.label} rows={range().map((n) => fill(i.row, { n }))} details={range().map((n) => fill(i.detail, { n }))} labels={LABELS} loading={loading()} done={count() >= LAST} error={error()} onMore={more} onRetry={retry} />
          <InfiniteScroll label={i.label} rows={range().map((n) => fill(i.row, { n }))} details={range().map((n) => fill(i.detail, { n }))} labels={LABELS} loading={loading()} done={count() >= LAST} error={error()} onMore={more} onRetry={retry} variant="plain" />
        </View>
      </Section>
    </View>
  );
}
