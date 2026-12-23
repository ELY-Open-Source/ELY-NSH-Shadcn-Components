import { signal, Text, View } from "nsh";
import { Button, LoadingButton } from "ely/shadcn";
import { copy } from "../copy/buttons";
import { Section } from "../section";

/** 0010 LoadingButton: while its work runs it takes no presses and its dots pulse. */
export function Demo() {
  const loading = signal(true);
  const done = signal(false);
  return (
    <View class="gap-6 items-start">
      <Section title={copy.sections.variants}>
        <View class="gap-2 items-start">
          <LoadingButton label={copy.loading.submit} loading={loading()} onPress={() => done.set(true)} />
          <LoadingButton label={copy.loading.sync} loading={loading()} variant="default" onPress={() => done.set(true)} />
          <LoadingButton label={copy.loading.processing} loading={loading()} variant="default" onPress={() => done.set(true)} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-2 items-start">
          <LoadingButton label={copy.loading.submit} loading={loading()} size="small" />
          <LoadingButton label={copy.loading.submit} loading={loading()} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="gap-2 items-start">
          <Button label={copy.loading.toggle} variant="ghost" onPress={() => loading.set(!loading())} />
          {done() ? <Text class="font-mono text-xs text-foreground">{copy.loading.done}</Text> : <View />}
        </View>
      </Section>
    </View>
  );
}
