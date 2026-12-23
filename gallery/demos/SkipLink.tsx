import { signal, Text, View } from "nsh";
import { SkipLink } from "ely/shadcn";
import { copy } from "../copy/links";
import { Section } from "../section";

const NAV = copy.nav.items.split(" | ").slice(0, 4);

/** A small page with its own skip link; following it rings the content it leads to. */
function Page(props: { variant?: "bar" }) {
  const skipped = signal(false);
  return (
    <View class="relative w-full max-w-md overflow-hidden rounded-xl border border-border">
      <SkipLink label={copy.skip.label} variant={props.variant} onPress={() => skipped.set(true)} />
      <View class="h-12 flex-row items-center gap-4 border-b border-border px-4">
        {NAV.map((name) => (
          <Text class="text-sm text-muted-foreground">{name}</Text>
        ))}
      </View>
      <View class={skipped() ? "m-2 gap-1 rounded-md p-3 ring-2 ring-ring" : "m-2 gap-1 rounded-md p-3"}>
        <Text class="font-semibold text-foreground">{copy.skip.heading}</Text>
        <Text class="text-sm text-muted-foreground">{copy.skip.body}</Text>
      </View>
    </View>
  );
}

/** 0120 SkipLink: Tab reveals it over the page's navigation. */
export function Demo() {
  return (
    <View class="gap-8">
      <Text class="text-sm text-muted-foreground">{copy.skip.hint}</Text>
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <Page />
          <Page variant="bar" />
        </View>
      </Section>
    </View>
  );
}
