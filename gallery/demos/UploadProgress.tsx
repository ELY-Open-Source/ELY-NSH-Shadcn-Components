import { signal, View } from "nsh";
import { Button, UploadProgress } from "ely/shadcn";
import { copy } from "../copy/files";
import { Section } from "../section";

const u = copy.uploadprogress;
const LABELS = [u.queued, u.uploading, u.done, u.failed, u.retry, u.cancel_a11y, u.rate, u.eta, u.summary, copy.fileupload.units];
const FILES = u.files.split(" | ");
const START = { progress: [1, 0.42, 0.18], states: [2, 1, 3] };

/** 0249 UploadProgress: the sending bar sweeps as it fills; a finished file stamps its check; a failed one retries. */
export function Demo() {
  const progress = signal(START.progress);
  const states = signal(START.states);
  const tick = () => {
    const next = progress().map((p, i) => (states()[i] === 1 ? Math.min(1, p + 0.2) : p));
    progress.set(next);
    states.set(states().map((s, i) => (s === 1 && next[i] >= 1 ? 2 : s)));
  };
  const retry = (i: number) => states.set(states().map((s, k) => (k === i ? 1 : s)));
  const cancel = (i: number) => states.set(states().map((s, k) => (k === i ? 3 : s)));
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <UploadProgress label={u.label} files={FILES} progress={progress()} states={states()} rates={[0, 2_400_000, 0]} etas={[0, 14, 0]} labels={LABELS} onRetry={({ index }) => retry(index)} onCancel={({ index }) => cancel(index)} />
          <UploadProgress label={u.label} files={FILES} progress={progress()} states={states()} labels={LABELS} variant="summary" onRetry={({ index }) => retry(index)} />
          <View class="flex-row flex-wrap gap-2">
            <Button label={u.uploading} variant="outline" onPress={tick} />
            <Button label={u.retry} variant="quiet" onPress={() => { progress.set(START.progress); states.set(START.states); }} />
          </View>
        </View>
      </Section>
    </View>
  );
}
