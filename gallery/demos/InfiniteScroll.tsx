import { signal, View } from "nsh";
import { InfiniteScroll } from "ely/shadcn";
import { copy } from "../copy/mobile";
import { Section } from "../section";

const LABELS = [copy.infinite.loading, copy.infinite.end, copy.infinite.retry];
const PATHS = ["/api/projects", "/api/deployments", "/login", "/api/usage", "/docs/limits"];
const REGIONS = ["iad1", "fra1", "hnd1"];
const PAGE = 20;
const ALL = 80;

const paths = (count: number) => Array.from({ length: count }, (_, i) => `GET ${PATHS[(i * 7) % PATHS.length]}`);
const answers = (count: number) => Array.from({ length: count }, (_, i) => `200 · ${12 + ((i * 37) % 90)} ms · ${REGIONS[i % REGIONS.length]}`);

/** 0296 InfiniteScroll: the second load fails once, to be tried again. */
export function Demo() {
  const phone = (variant?: "numbered") => {
    const count = signal(PAGE);
    const loading = signal(false);
    const error = signal("");
    const failed = signal(false);
    const load = () => {
      error.set("");
      loading.set(true);
      setTimeout(() => {
        loading.set(false);
        if (count() === PAGE * 2 && !failed()) {
          failed.set(true);
          error.set(copy.infinite.failed);
        } else count.set(count() + PAGE);
      }, 900);
    };
    return (
      <View class="h-112 w-full max-w-sm overflow-hidden rounded-xl border border-border bg-background" accessibilityState={{ busy: loading() }}>
        <InfiniteScroll label={copy.infinite.label} rows={paths(count())} details={answers(count())} labels={LABELS} loading={loading()} done={count() >= ALL} error={error()} variant={variant} onMore={load} onRetry={load} />
      </View>
    );
  };
  const foot = (state: { loading?: boolean; done?: boolean; error?: string }) => {
    const trying = signal(state.loading ?? false);
    const retry = () => {
      trying.set(true);
      setTimeout(() => trying.set(false), 900);
    };
    return (
      <View class="h-90 w-full max-w-sm overflow-hidden rounded-xl border border-border bg-background" accessibilityState={{ busy: trying() }}>
        <InfiniteScroll label={copy.infinite.label} rows={paths(3)} details={answers(3)} labels={LABELS} loading={trying()} done={state.done} error={trying() ? "" : state.error} onRetry={retry} />
      </View>
    );
  };
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {phone()}
          {phone("numbered")}
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="gap-6">
          {foot({ loading: true })}
          {foot({ error: copy.infinite.failed })}
          {foot({ done: true })}
        </View>
      </Section>
    </View>
  );
}
