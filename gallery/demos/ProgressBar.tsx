import { signal, View } from "nsh";
import { Button, ProgressBar } from "ely/shadcn";
import { copy } from "../copy/feedback";
import { Section } from "../section";

const STEP = 20;

/** 0077 ProgressBar: an upload, a share of an allowance and a wait of unknown length. */
export function Demo() {
  const sent = signal(40);
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-md items-start gap-8">
          <View class="w-full gap-4">
            <ProgressBar label={copy.progress.label} value={sent()} format={copy.progress.value} />
            <View class="flex-row">
              <Button label={copy.progress.next} variant="outline" size="small" onPress={() => sent.set(sent() < 100 ? sent() + STEP : 0)} />
            </View>
          </View>
          <View class="w-full">
            <ProgressBar label={copy.progress.quota} value={72.4} format={copy.progress.value} variant="segments" />
          </View>
          <View class="w-full">
            <ProgressBar label={copy.progress.waiting} variant="indeterminate" />
          </View>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="w-full max-w-md gap-6">
          <ProgressBar label={copy.progress.label} value={sent()} size="small" />
          <ProgressBar label={copy.progress.label} value={sent()} />
          <ProgressBar label={copy.progress.label} value={sent()} size="large" />
        </View>
      </Section>
    </View>
  );
}
