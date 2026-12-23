import { signal, View } from "nsh";
import { UploadProgress } from "ely/shadcn";
import { copy } from "../copy/files";
import { Section } from "../section";

const u = copy.uploadprogress;
const LABELS = [u.queued, u.uploading, u.done, u.failed, u.retry, u.cancel_a11y, u.rate, u.eta, u.summary, copy.units];
const FILES = ["index.html", "product-tour.mp4", "customers.csv", "fonts.zip"];
const [UPLOADING, DONE, FAILED] = [1, 2, 3];

/** 0249 UploadProgress: a failed file is sent again after a press on its button; a canceled one counts as failed. */
export function Demo() {
  const states = signal([DONE, UPLOADING, FAILED, 0]);
  const progress = signal([1, 0.42, 0.18, 0]);
  const put = (list: number[], at: number, value: number) => list.map((old, i) => (i === at ? value : old));
  const send = (at: number) => {
    const share = Math.min(1, progress()[at] + 0.08);
    progress.set(put(progress(), at, share));
    states.set(put(states(), at, share < 1 ? UPLOADING : DONE));
    if (share < 1) setTimeout(() => states()[at] === UPLOADING && send(at), 200);
  };
  const queue = (variant?: "summary") => (
    <UploadProgress
      label={u.label}
      files={FILES}
      states={states()}
      progress={progress()}
      rates={[0, 2_400_000, 0, 0]}
      etas={[0, 14, 0, 0]}
      labels={LABELS}
      variant={variant}
      onRetry={({ index }) => send(index)}
      onCancel={({ index }) => states.set(put(states(), index, FAILED))}
    />
  );
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-lg gap-8">
          {queue()}
          {queue("summary")}
        </View>
      </Section>
    </View>
  );
}
