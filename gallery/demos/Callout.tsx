import { Text, View } from "nsh";
import { Callout } from "ely/shadcn";
import { copy } from "../copy/overlays";
import { Section } from "../section";

/** 0196 Callout: a note under a figure, and a warning under a variable. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-8">
          <View class="gap-2">
            <Text class="text-sm text-muted-foreground">{copy.callout.metric}</Text>
            <Text class="text-2xl font-semibold tabular-nums text-foreground">412 ms</Text>
            <Callout title={copy.callout.title} body={copy.callout.body} />
          </View>
          <View class="gap-2">
            <View class="w-full max-w-xs rounded-md border border-border px-3 py-2">
              <Text class="font-mono text-[13px] text-foreground">DATABASE_URL</Text>
            </View>
            <Callout title={copy.callout.warning_title} body={copy.callout.warning_body} variant="warning" />
          </View>
        </View>
      </Section>
    </View>
  );
}
