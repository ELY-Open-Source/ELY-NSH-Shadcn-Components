import { cleanup, signal, View } from "nsh";
import { UploadProgress } from "ely/shadcn";
import { copy } from "../copy/files";
import { Section } from "../section";

const u = copy.uploadprogress;
const LABELS = [u.queued, u.uploading, u.done, u.failed, u.retry, u.cancel_a11y, u.rate, u.eta, u.summary, copy.units];
const FILES = ["index.html", "product-tour.mp4", "customers.csv", "fonts.zip"];
const BYTES = [18_420, 41_200_000, 3_880_000, 9_600_000];
const RATE = 2_400_000;
const TICK_MS = 200;
const [QUEUED, UPLOADING, DONE, FAILED] = [0, 1, 2, 3];

/** 0249 UploadProgress: files go one after the other; a press sends a failed one again, a canceled one counts as failed. */
export function Demo() {
  const states = signal([DONE, UPLOADING, FAILED, QUEUED]);
  const sent = signal([1, 0.42, 0.18, 0]);
  const put = (list: number[], at: number, value: number) => list.map((old, i) => (i === at ? value : old));
  const tick = () => {
    const at = states().indexOf(UPLOADING);
    const next = at < 0 ? states().indexOf(QUEUED) : at;
    if (next < 0) return;
    const share = Math.min(1, sent()[next] + (RATE * TICK_MS) / 1000 / BYTES[next]);
    sent.set(put(sent(), next, share));
    states.set(put(states(), next, share < 1 ? UPLOADING : DONE));
  };
  const timer = setInterval(tick, TICK_MS);
  cleanup(() => clearInterval(timer));
  const queue = (variant?: "summary") => (
    <UploadProgress
      label={u.label}
      files={FILES}
      states={states()}
      progress={sent()}
      rates={FILES.map(() => RATE)}
      etas={sent().map((share, i) => Math.ceil(((1 - share) * BYTES[i]) / RATE))}
      labels={LABELS}
      variant={variant}
      onRetry={({ index }) => states.set(put(states(), index, QUEUED))}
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
