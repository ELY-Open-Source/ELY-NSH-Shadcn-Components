import { signal, View } from "nsh";
import { Button, ProgressBar } from "ely/shadcn";
import { copy } from "../copy/feedback";
import { Section } from "../section";

/** 0077 ProgressBar: the fill slides to each new value; cells light up to it; the scan look runs while the end is unknown. */
export function Demo() {
  const value = signal(35);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <ProgressBar label={copy.progress.label} value={value()} format={copy.progress.value} />
          <ProgressBar label={copy.progress.label} value={value()} format={copy.progress.value} variant="segments" />
          <ProgressBar label={copy.progress.scan} variant="indeterminate" />
          <Button label={copy.progress.label} variant="outline" onPress={() => value.set((value() + 20) % 120)} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <ProgressBar label={copy.progress.label} value={value()} size="small" />
          <ProgressBar label={copy.progress.label} value={value()} size="large" />
        </View>
      </Section>
    </View>
  );
}
