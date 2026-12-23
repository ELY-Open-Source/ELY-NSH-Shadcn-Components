import { signal, Text, View } from "nsh";
import { SkipLink } from "ely/shadcn";
import { copy } from "../copy/links";
import { Section } from "../section";

/** 0120 SkipLink: Tab reveals it over the page; a press lights the main panel it skips to. */
export function Demo() {
  const skipped = signal(false);
  const page = (variant?: "key") => (
    <View class="relative border border-border h-40 overflow-hidden">
      <SkipLink label={copy.skip.label} variant={variant} onPress={() => skipped.set(true)} />
      <View class={skipped() ? "m-4 p-3 border-2 border-ring" : "m-4 p-3 border border-border"}>
        <Text class="font-mono text-sm text-foreground">{copy.skip.heading}</Text>
        <Text class="font-mono text-xs text-muted-foreground">{copy.skip.body}</Text>
      </View>
    </View>
  );
  return (
    <View class="gap-6">
      <Text class="font-mono text-xs text-muted-foreground">{copy.skip.hint}</Text>
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          {page()}
          {page("key")}
        </View>
      </Section>
    </View>
  );
}
